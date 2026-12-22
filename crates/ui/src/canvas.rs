//! The connected keyboard as the view model draws it, turned the way it sits. The body and the caps are
//! drawn; over each cap lies a button — for clicking, focus, its tooltip and its name for assistive tools. A
//! key shows its number and what it does.
//!
//! Dragging over it goes to the view model, in the drawing's space: a key onto another swaps them, from an empty spot a
//! rectangle chooses several, and those chosen move together. A press that moves less than a few pixels stays a click.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use adw::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gdk, glib, graphene, gsk};
use presentation::{ControlDrawing, ControlFace, ControlRef, KeyboardDrawing, KnobAction, LayoutPoint, LayoutRect};

use crate::i18n::t;
use crate::names::{caption_text, control_title};
use crate::widgets::keep_left_to_right;

/// Where a drawing in layout space lands in a widget: scaled to fit, in the middle.
#[derive(Clone, Copy, Debug)]
pub struct Placement {
    scale: f64,
    origin_x: f64,
    origin_y: f64,
    bounds: LayoutRect,
}

impl Placement {
    pub fn fit(bounds: LayoutRect, width: f64, height: f64, margin: f64) -> Self {
        let scale = ((width - 2.0 * margin) / bounds.width).min((height - 2.0 * margin) / bounds.height).max(0.01);
        Self {
            scale,
            origin_x: (width - bounds.width * scale) / 2.0,
            origin_y: (height - bounds.height * scale) / 2.0,
            bounds,
        }
    }

    pub fn scale(&self) -> f64 {
        self.scale
    }

    /// A point in the widget as a point in the drawing's space.
    pub fn point(&self, x: f64, y: f64) -> LayoutPoint {
        LayoutPoint::new(
            self.bounds.x + (x - self.origin_x) / self.scale,
            self.bounds.y + (y - self.origin_y) / self.scale,
        )
    }

    pub fn rect(&self, rect: &LayoutRect) -> graphene::Rect {
        graphene::Rect::new(
            (self.origin_x + (rect.x - self.bounds.x) * self.scale) as f32,
            (self.origin_y + (rect.y - self.bounds.y) * self.scale) as f32,
            (rect.width * self.scale) as f32,
            (rect.height * self.scale) as f32,
        )
    }
}

/// What a click on a control does.
type SelectHandler = Rc<dyn Fn(ControlRef)>;

/// A drag over the keyboard, in the drawing's space.
#[derive(Clone, Copy, Debug)]
pub enum CanvasDragEvent {
    Began(LayoutPoint),
    Moved(LayoutPoint),
    Ended(LayoutPoint),
    Cancelled,
}

type DragHandler = Rc<dyn Fn(CanvasDragEvent)>;

/// How far, in pixels, a press moves before it is a drag rather than a click.
const DRAG_THRESHOLD: f64 = 6.0;

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct KeyboardCanvas {
        pub(super) drawing: RefCell<Option<KeyboardDrawing>>,
        pub(super) buttons: RefCell<Vec<gtk::Button>>,
        pub(super) on_select: RefCell<Option<SelectHandler>>,
        pub(super) on_drag: RefCell<Option<DragHandler>>,
        /// Where the press began, and whether it moved far enough to be a drag.
        pub(super) press: Cell<Option<(f64, f64)>>,
        pub(super) dragging: Cell<bool>,
        pub(super) simulated: Cell<bool>,
        /// "Simulator" on the body's top edge, while a simulated keyboard is drawn.
        pub(super) badge: RefCell<Option<gtk::Label>>,
    }

    impl std::fmt::Debug for KeyboardCanvas {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.debug_struct("KeyboardCanvas").field("drawing", &self.drawing.borrow().is_some()).finish_non_exhaustive()
        }
    }

    #[glib::object_subclass]
    impl ObjectSubclass for KeyboardCanvas {
        const NAME: &'static str = "MkKeyboardCanvas";
        type Type = super::KeyboardCanvas;
        type ParentType = gtk::Widget;
    }

    impl ObjectImpl for KeyboardCanvas {
        fn dispose(&self) {
            while let Some(child) = self.obj().first_child() {
                child.unparent();
            }
        }
    }

    impl WidgetImpl for KeyboardCanvas {
        fn measure(&self, orientation: gtk::Orientation, _for_size: i32) -> (i32, i32, i32, i32) {
            match orientation {
                gtk::Orientation::Horizontal => (240, 720, -1, -1),
                _ => (200, 300, -1, -1),
            }
        }

        fn size_allocate(&self, width: i32, height: i32, _baseline: i32) {
            let drawing = self.drawing.borrow();
            let Some(drawing) = drawing.as_ref() else { return };
            let placement = Placement::fit(drawing.bounds, f64::from(width), f64::from(height), 14.0);
            if let Some(badge) = self.badge.borrow().as_ref() {
                let frame = placement.rect(&drawing.frame);
                let (_, badge_width, ..) = badge.measure(gtk::Orientation::Horizontal, -1);
                let (_, badge_height, ..) = badge.measure(gtk::Orientation::Vertical, -1);
                let x = (frame.x() + frame.width() / 2.0).round() as i32 - badge_width / 2;
                let y = frame.y().round() as i32 - badge_height / 2;
                badge.size_allocate(&gtk::Allocation::new(x, y, badge_width, badge_height), -1);
            }
            for (button, control) in self.buttons.borrow().iter().zip(&drawing.controls) {
                let rect = placement.rect(&moved(drawing, control));
                let (minimum_width, ..) = button.measure(gtk::Orientation::Horizontal, -1);
                let (minimum_height, ..) = button.measure(gtk::Orientation::Vertical, -1);
                let width = (rect.width().round() as i32).max(minimum_width);
                let height = (rect.height().round() as i32).max(minimum_height);
                let x = (rect.x() + rect.width() / 2.0).round() as i32 - width / 2;
                let y = (rect.y() + rect.height() / 2.0).round() as i32 - height / 2;
                button.size_allocate(&gtk::Allocation::new(x, y, width, height), -1);
            }
        }

        fn snapshot(&self, snapshot: &gtk::Snapshot) {
            let widget = self.obj();
            if let Some(drawing) = self.drawing.borrow().as_ref() {
                let placement =
                    Placement::fit(drawing.bounds, f64::from(widget.width()), f64::from(widget.height()), 14.0);
                draw_body(snapshot, &placement, drawing, self.simulated.get());
                let accent = adw::StyleManager::default().accent_color_rgba();
                // What is dragged goes over the rest.
                for control in drawing.controls.iter().filter(|control| !control.is_dragged) {
                    draw_control(snapshot, &placement, drawing, control, &accent);
                }
                for control in drawing.controls.iter().filter(|control| control.is_dragged) {
                    draw_control(snapshot, &placement, drawing, control, &accent);
                }
                if let Some(marquee) = &drawing.marquee {
                    let rect = placement.rect(marquee);
                    let fill = gdk::RGBA::new(accent.red(), accent.green(), accent.blue(), 0.15);
                    snapshot.append_color(&fill, &rect);
                    snapshot.append_border(&gsk::RoundedRect::from_rect(rect, 0.0), &[1.0; 4], &[accent; 4]);
                }
            }
            let mut child = widget.first_child();
            while let Some(current) = child {
                widget.snapshot_child(&current, snapshot);
                child = current.next_sibling();
            }
        }
    }
}

glib::wrapper! {
    pub struct KeyboardCanvas(ObjectSubclass<imp::KeyboardCanvas>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Default for KeyboardCanvas {
    fn default() -> Self {
        let canvas: Self = glib::Object::new();
        canvas.set_direction(gtk::TextDirection::Ltr);
        canvas.watch_drags();
        canvas
    }
}

impl KeyboardCanvas {
    pub fn connect_select(&self, handler: impl Fn(ControlRef) + 'static) {
        *self.imp().on_select.borrow_mut() = Some(Rc::new(handler));
    }

    pub fn connect_drag(&self, handler: impl Fn(CanvasDragEvent) + 'static) {
        *self.imp().on_drag.borrow_mut() = Some(Rc::new(handler));
    }

    /// Where `x`, `y` in the widget is in the drawing's space.
    fn layout_point(&self, x: f64, y: f64) -> Option<LayoutPoint> {
        let drawing = self.imp().drawing.borrow();
        let bounds = drawing.as_ref()?.bounds;
        Some(Placement::fit(bounds, f64::from(self.width()), f64::from(self.height()), 14.0).point(x, y))
    }

    fn send_drag(&self, event: CanvasDragEvent) {
        let handler = self.imp().on_drag.borrow().clone();
        if let Some(handler) = handler {
            handler(event);
        }
    }

    /// Watches presses before the buttons do; one that moves far enough is taken from them — then it is no click — and
    /// becomes a drag.
    fn watch_drags(&self) {
        let gesture = gtk::GestureDrag::new();
        gesture.set_propagation_phase(gtk::PropagationPhase::Capture);
        let canvas = self.downgrade();
        gesture.connect_drag_begin(move |_, x, y| {
            let Some(canvas) = canvas.upgrade() else { return };
            canvas.imp().press.set(Some((x, y)));
            canvas.imp().dragging.set(false);
        });
        let canvas = self.downgrade();
        gesture.connect_drag_update(move |gesture, dx, dy| {
            let Some(canvas) = canvas.upgrade() else { return };
            let imp = canvas.imp();
            let Some((x, y)) = imp.press.get() else { return };
            if !imp.dragging.get() {
                if dx.hypot(dy) < DRAG_THRESHOLD {
                    return;
                }
                gesture.set_state(gtk::EventSequenceState::Claimed);
                imp.dragging.set(true);
                if let Some(start) = canvas.layout_point(x, y) {
                    canvas.send_drag(CanvasDragEvent::Began(start));
                }
            }
            if let Some(point) = canvas.layout_point(x + dx, y + dy) {
                canvas.send_drag(CanvasDragEvent::Moved(point));
            }
        });
        let canvas = self.downgrade();
        gesture.connect_drag_end(move |_, dx, dy| {
            let Some(canvas) = canvas.upgrade() else { return };
            let imp = canvas.imp();
            let press = imp.press.take();
            if !imp.dragging.replace(false) {
                return;
            }
            if let Some(point) = press.and_then(|(x, y)| canvas.layout_point(x + dx, y + dy)) {
                canvas.send_drag(CanvasDragEvent::Ended(point));
            }
        });
        let canvas = self.downgrade();
        gesture.connect_cancel(move |_, _| {
            let Some(canvas) = canvas.upgrade() else { return };
            canvas.imp().press.set(None);
            if canvas.imp().dragging.replace(false) {
                canvas.send_drag(CanvasDragEvent::Cancelled);
            }
        });
        self.add_controller(gesture);
    }

    /// Draws `drawing`; the buttons are made again only when the controls are others.
    pub fn set_drawing(&self, drawing: Option<KeyboardDrawing>) {
        let imp = self.imp();
        let same_controls = {
            let current = imp.drawing.borrow();
            match (current.as_ref(), drawing.as_ref()) {
                (Some(current), Some(new)) => {
                    current.controls.len() == new.controls.len()
                        && current
                            .controls
                            .iter()
                            .zip(&new.controls)
                            .all(|(a, b)| a.control == b.control && a.face == b.face)
                }
                (None, None) => true,
                _ => false,
            }
        };
        if !same_controls {
            for button in imp.buttons.borrow_mut().drain(..) {
                button.unparent();
            }
            if let Some(drawing) = &drawing {
                let buttons = drawing.controls.iter().map(|control| self.make_button(control)).collect();
                *imp.buttons.borrow_mut() = buttons;
            }
        }
        if let Some(drawing) = &drawing {
            for (button, control) in imp.buttons.borrow().iter().zip(&drawing.controls) {
                update_button(button, control);
            }
        }
        *imp.drawing.borrow_mut() = drawing;
        self.queue_allocate();
        self.queue_draw();
    }

    /// Marks the keyboard as a simulated one: an orange outline, and a badge on its top edge.
    pub fn set_simulated(&self, simulated: bool) {
        let imp = self.imp();
        if imp.simulated.replace(simulated) == simulated {
            return;
        }
        if simulated {
            let badge = gtk::Label::new(Some(&t("Simulator")));
            badge.add_css_class("simulator-badge");
            badge.set_parent(self);
            *imp.badge.borrow_mut() = Some(badge);
        } else if let Some(badge) = imp.badge.borrow_mut().take() {
            badge.unparent();
        }
        self.queue_allocate();
        self.queue_draw();
    }

    fn make_button(&self, control: &ControlDrawing) -> gtk::Button {
        let button = gtk::Button::new();
        button.add_css_class("canvas-control");
        match control.face {
            ControlFace::Key(number) => {
                let content = gtk::Box::new(gtk::Orientation::Vertical, 0);
                let number = gtk::Label::builder()
                    .label(number.to_string())
                    .halign(gtk::Align::Start)
                    .margin_start(6)
                    .margin_top(3)
                    .build();
                number.add_css_class("key-number");
                // A long name breaks after a "+" (see `update_button`), between letters only when a part is too long
                // for the key — and then with no hyphen put in: "Shift+Su-per+E" read as a word that isn't there.
                let unhyphenated = gtk::pango::AttrList::new();
                unhyphenated.insert(gtk::pango::AttrInt::new_insert_hyphens(false));
                let caption = gtk::Label::builder()
                    .attributes(&unhyphenated)
                    .wrap(true)
                    .wrap_mode(gtk::pango::WrapMode::WordChar)
                    .lines(3)
                    .ellipsize(gtk::pango::EllipsizeMode::End)
                    .justify(gtk::Justification::Center)
                    .vexpand(true)
                    .valign(gtk::Align::Center)
                    .margin_start(3)
                    .margin_end(3)
                    .max_width_chars(8)
                    .build();
                caption.add_css_class("caption");
                content.append(&number);
                content.append(&caption);
                button.set_child(Some(&content));
            }
            ControlFace::Knob(action) => {
                button.add_css_class("knob");
                let icon = match action {
                    KnobAction::RotateLeft | KnobAction::PressRotateLeft => "object-rotate-left-symbolic",
                    KnobAction::Press => "media-record-symbolic",
                    KnobAction::RotateRight | KnobAction::PressRotateRight => "object-rotate-right-symbolic",
                };
                button.set_child(Some(&gtk::Image::from_icon_name(icon)));
            }
        }
        let target = control.control;
        let canvas = self.downgrade();
        button.connect_clicked(move |_| {
            let Some(canvas) = canvas.upgrade() else { return };
            let handler = canvas.imp().on_select.borrow().clone();
            if let Some(handler) = handler {
                handler(target);
            }
        });
        // A picture of the keyboard: as it is, in every language.
        keep_left_to_right(&button);
        button.set_parent(self);
        button
    }
}

fn update_button(button: &gtk::Button, control: &ControlDrawing) {
    let title = control_title(control.control.title());
    let caption = caption_text(&control.caption);
    let tooltip = if control.caption.is_assigned() { format!("{title}: {caption}") } else { title.clone() };
    button.set_tooltip_text(Some(&tooltip));
    button.update_property(&[gtk::accessible::Property::Label(&tooltip)]);
    if control.led_color.is_some() {
        button.add_css_class("lit");
    } else {
        button.remove_css_class("lit");
    }
    if let ControlFace::Key(_) = control.face
        && let Some(caption_label) =
            button.child().and_then(|content| content.last_child()).and_downcast::<gtk::Label>()
    {
        // A break after each "+", so "Shift+Super+E" wraps at its keys and not inside "Super". The tooltip and the
        // accessible name keep the plain text.
        caption_label.set_label(&caption.replace('+', "+\u{200B}"));
    }
}

fn rgba(white: f32, alpha: f32) -> gdk::RGBA {
    gdk::RGBA::new(white, white, white, alpha)
}

/// The simulator's colour: the bar across the window, the outline here, the header's dot (style.css).
const SIMULATOR_ORANGE: gdk::RGBA = gdk::RGBA::new(0xC2 as f32 / 255.0, 0x41 as f32 / 255.0, 0x0C as f32 / 255.0, 1.0);

/// The keyboard's body: a dark slab with a soft shadow, outlined in orange when it is a simulated keyboard.
fn draw_body(snapshot: &gtk::Snapshot, placement: &Placement, drawing: &KeyboardDrawing, simulated: bool) {
    let rect = placement.rect(&drawing.frame);
    let rounded = gsk::RoundedRect::from_rect(rect, (24.0 * placement.scale()) as f32);
    snapshot.append_outset_shadow(&rounded, &gdk::RGBA::new(0.0, 0.0, 0.0, 0.3), 0.0, 3.0, 0.0, 8.0);
    snapshot.push_rounded_clip(&rounded);
    snapshot.append_linear_gradient(
        &rect,
        &graphene::Point::new(rect.x(), rect.y()),
        &graphene::Point::new(rect.x(), rect.y() + rect.height()),
        &[gsk::ColorStop::new(0.0, rgba(0.28, 1.0)), gsk::ColorStop::new(1.0, rgba(0.19, 1.0))],
    );
    snapshot.pop();
    if simulated {
        snapshot.append_border(&rounded, &[4.0; 4], &[SIMULATOR_ORANGE; 4]);
    }
}

/// Where a control is drawn: in its place, or moved with the drag.
fn moved(drawing: &KeyboardDrawing, control: &ControlDrawing) -> LayoutRect {
    match drawing.drag_offset.filter(|_| control.is_dragged) {
        Some(offset) => LayoutRect { x: control.rect.x + offset.x, y: control.rect.y + offset.y, ..control.rect },
        None => control.rect,
    }
}

/// A key's cap or a knob's action, its outline showing whether it is selected, chosen with others or where a dragged
/// control would land, and whether it changed.
fn draw_control(
    snapshot: &gtk::Snapshot,
    placement: &Placement,
    drawing: &KeyboardDrawing,
    control: &ControlDrawing,
    accent: &gdk::RGBA,
) {
    let rect = placement.rect(&moved(drawing, control));
    let marked = control.is_selected || control.is_grouped || control.is_drop_target;
    let (radius, top, bottom, outline, outline_width) = match control.face {
        ControlFace::Key(_) => {
            let (top, bottom) = match control.led_color {
                Some(color) => {
                    let base = gdk::RGBA::new(
                        f32::from(color.red) / 255.0,
                        f32::from(color.green) / 255.0,
                        f32::from(color.blue) / 255.0,
                        1.0,
                    );
                    (lighten(&base, 0.12), base)
                }
                None => (rgba(0.46, 1.0), rgba(0.38, 1.0)),
            };
            let (outline, width) = if marked { (*accent, 3.0) } else { (rgba(1.0, 0.15), 1.0) };
            ((10.0 * placement.scale()) as f32, top, bottom, outline, width)
        }
        ControlFace::Knob(action) => {
            let shade = if action == KnobAction::Press { 0.46 } else { 0.36 };
            let (outline, width) = if marked {
                (*accent, 3.0)
            } else if control.caption.is_assigned() {
                (gdk::RGBA::new(0.2, 0.82, 0.48, 0.75), 1.5)
            } else {
                (rgba(1.0, 0.15), 1.5)
            };
            (rect.width().min(rect.height()) / 2.0, rgba(shade + 0.04, 1.0), rgba(shade - 0.04, 1.0), outline, width)
        }
    };
    let rounded = gsk::RoundedRect::from_rect(rect, radius);
    snapshot.push_rounded_clip(&rounded);
    snapshot.append_linear_gradient(
        &rect,
        &graphene::Point::new(rect.x(), rect.y()),
        &graphene::Point::new(rect.x(), rect.y() + rect.height()),
        &[gsk::ColorStop::new(0.0, top), gsk::ColorStop::new(1.0, bottom)],
    );
    if control.is_drop_target {
        snapshot.append_color(&gdk::RGBA::new(accent.red(), accent.green(), accent.blue(), 0.35), &rect);
    }
    snapshot.pop();
    snapshot.append_border(&rounded, &[outline_width; 4], &[outline; 4]);
    if control.is_changed {
        let inset = if matches!(control.face, ControlFace::Key(_)) { 5.0 } else { 1.0 };
        let dot = graphene::Rect::new(rect.x() + rect.width() - inset - 7.0, rect.y() + inset, 7.0, 7.0);
        let dot = gsk::RoundedRect::from_rect(dot, 3.5);
        snapshot.push_rounded_clip(&dot);
        snapshot.append_color(&gdk::RGBA::new(1.0, 0.47, 0.0, 1.0), dot.bounds());
        snapshot.pop();
    }
}

fn lighten(color: &gdk::RGBA, amount: f32) -> gdk::RGBA {
    let up = |channel: f32| channel + (1.0 - channel) * amount;
    gdk::RGBA::new(up(color.red()), up(color.green()), up(color.blue()), color.alpha())
}
