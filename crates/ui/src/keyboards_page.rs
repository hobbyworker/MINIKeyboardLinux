//! Preferences ▸ Keyboards: each keyboard's options — the keyboards connected before, and the one connected now. A
//! keyboard is told apart by what it tells: two that tell the same share their options. The 1189:8890 has its
//! lighting workaround and the keys beyond its vendor tool; a 884x keyboard that answers, the way the app talks to it.

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use adw::prelude::*;
use gtk::glib;
use presentation::{
    CommunicationChoice, CommunicationState, EditorModel, ExtensionAvailability, ExtensionSetting, KeyExtension,
    KeyboardSettings, KeyboardSettingsKind, PendingSwitch,
};

use crate::i18n::{t, tf};
use crate::names::{communication_detail, communication_status, communication_title};

pub const PAGE: &str = "keyboards";

/// The page, made again whenever what it shows changes.
struct KeyboardsPage {
    /// Held weakly: the page holds this ([`keep_with`]).
    page: glib::WeakRef<adw::PreferencesPage>,
    editor: Rc<EditorModel>,
    groups: RefCell<Vec<adw::PreferencesGroup>>,
    /// Empty until the user picks one: then the one connected, or else the first.
    chosen: RefCell<String>,
    shown: RefCell<Option<Shown>>,
    scheduled: Cell<bool>,
}

/// What the page was made for.
#[derive(PartialEq)]
struct Shown {
    keyboards: Vec<KeyboardSettings>,
    can_change: bool,
    /// The ID of the keyboard shown.
    chosen: String,
    /// The question before a change of communication: the choice picked is not the one in use while it is asked, nor
    /// after Cancel.
    asking: Option<PendingSwitch>,
}

pub fn keyboards_page(editor: &Rc<EditorModel>) -> adw::PreferencesPage {
    let page =
        adw::PreferencesPage::builder().name(PAGE).title(t("Keyboards")).icon_name("input-keyboard-symbolic").build();
    let state = Rc::new(KeyboardsPage {
        page: page.downgrade(),
        editor: editor.clone(),
        groups: RefCell::default(),
        chosen: RefCell::default(),
        shown: RefCell::default(),
        scheduled: Cell::new(false),
    });
    state.refresh();
    let weak = Rc::downgrade(&state);
    editor.subscribe(move || schedule(&weak));
    // The page keeps its state; the editor's listener holds it only weakly.
    keep_with(&page, state);
    page
}

/// Ties `state` to the page's life.
fn keep_with(page: &adw::PreferencesPage, state: Rc<KeyboardsPage>) {
    let kept = RefCell::new(Some(state));
    page.connect_destroy(move |_| {
        kept.borrow_mut().take();
    });
}

/// Refreshes once the change is done — never in the middle of the signal that made it.
fn schedule(weak: &Weak<KeyboardsPage>) {
    let Some(state) = weak.upgrade() else { return };
    if state.scheduled.replace(true) {
        return;
    }
    let weak = weak.clone();
    glib::idle_add_local_once(move || {
        if let Some(state) = weak.upgrade() {
            state.scheduled.set(false);
            state.refresh();
        }
    });
}

impl KeyboardsPage {
    fn refresh(self: &Rc<Self>) {
        let Some(page) = self.page.upgrade() else { return };
        let keyboards = self.editor.keyboard_settings();
        let can_change = self.editor.can_change_communication();
        let chosen = {
            let picked = self.chosen.borrow();
            keyboards
                .iter()
                .find(|keyboard| keyboard.id == *picked)
                .or_else(|| keyboards.iter().find(|keyboard| keyboard.is_connected))
                .or(keyboards.first())
                .map(|keyboard| keyboard.id.clone())
                .unwrap_or_default()
        };
        let now = Shown { keyboards, can_change, chosen, asking: self.editor.pending_switch() };
        if self.shown.borrow().as_ref() == Some(&now) {
            return;
        }
        for group in self.groups.borrow_mut().drain(..) {
            page.remove(&group);
        }
        let Shown { keyboards, can_change, chosen, .. } = &now;
        match keyboards.iter().find(|keyboard| keyboard.id == *chosen) {
            None => {
                let group = adw::PreferencesGroup::builder()
                    .description(escaped(&t("Keyboards appear here once they have been connected.")))
                    .build();
                self.add(group);
            }
            Some(keyboard) => {
                self.add(self.picker(keyboards, keyboard));
                match &keyboard.kind {
                    KeyboardSettingsKind::K8890 { report_id, prevents_lighting_key_repeat, extensions } => {
                        self.add(self.workaround(&keyboard.id, *prevents_lighting_key_repeat));
                        self.add(self.extensions(&keyboard.id, *report_id, extensions));
                    }
                    KeyboardSettingsKind::Identified { communication, .. } => {
                        self.add(self.communication(&keyboard.id, communication, *can_change));
                    }
                }
            }
        }
        *self.shown.borrow_mut() = Some(now);
    }

    fn add(&self, group: adw::PreferencesGroup) {
        if let Some(page) = self.page.upgrade() {
            page.add(&group);
        }
        self.groups.borrow_mut().push(group);
    }

    fn picker(self: &Rc<Self>, keyboards: &[KeyboardSettings], chosen: &KeyboardSettings) -> adw::PreferencesGroup {
        let group = adw::PreferencesGroup::builder()
            .description(escaped(&t(
                "Keyboards appear here once they have been connected. Keyboards that report the same share their options.",
            )))
            .build();
        let titles: Vec<String> = keyboards.iter().map(title).collect();
        // The name under the title: beside it, the long ones are cut short.
        let row = adw::ComboRow::builder()
            .title(t("Keyboard"))
            .use_subtitle(true)
            .model(&gtk::StringList::new(&titles.iter().map(String::as_str).collect::<Vec<_>>()))
            .build();
        let index = keyboards.iter().position(|keyboard| keyboard.id == chosen.id).unwrap_or(0);
        row.set_selected(index as u32);
        let ids: Vec<String> = keyboards.iter().map(|keyboard| keyboard.id.clone()).collect();
        let weak = Rc::downgrade(self);
        row.connect_selected_notify(move |row| {
            let (Some(state), Some(id)) = (weak.upgrade(), ids.get(row.selected() as usize)) else { return };
            state.chosen.replace(id.clone());
            schedule(&weak);
        });
        group.add(&row);
        group
    }

    fn workaround(&self, id: &str, prevents: bool) -> adw::PreferencesGroup {
        let group = adw::PreferencesGroup::builder()
            .title(escaped(&t("Firmware Workarounds")))
            .description(escaped(&t("After its lighting is saved, the 1189:8890 keyboard repeats a key's first stroke without end when the key is pressed (its maker's software does the same). With this on, the app sends one more save after the lighting to stop that; the keys stay as they were. Off, the app sends just what the maker's software sends.")))
            .build();
        let row = adw::SwitchRow::builder()
            .title(t("Prevent key repeat after changing the lighting"))
            .active(prevents)
            .build();
        let (editor, id) = (self.editor.clone(), id.to_owned());
        row.connect_active_notify(move |row| editor.set_prevents_lighting_key_repeat(row.is_active(), &id));
        group.add(&row);
        group
    }

    fn extensions(&self, id: &str, report_id: u8, extensions: &[ExtensionSetting]) -> adw::PreferencesGroup {
        let group = adw::PreferencesGroup::builder()
            .title(escaped(&t("Beyond the Maker’s Software")))
            .description(escaped(&t("The maker’s software doesn’t offer these. The app sends them in the keyboard’s own form; whether the keyboard acts on them is up to its firmware.")))
            .build();
        for setting in extensions {
            let title = match setting.kind {
                // Key names, the same in every language.
                KeyExtension::FunctionKeys => "F13–F24".to_owned(),
                KeyExtension::MediaKeys => t("More media keys"),
            };
            let (subtitle, icon, style) = match setting.availability {
                ExtensionAvailability::Tested => {
                    (tf("Tested with report ID %lld.", &[&report_id]), Some("object-select-symbolic"), "success")
                }
                ExtensionAvailability::Untested => (
                    tf("Not tested with report ID %lld — it may not work.", &[&report_id]),
                    Some("dialog-warning-symbolic"),
                    "warning",
                ),
                ExtensionAvailability::Unavailable => (
                    tf(
                        "Report ID %lld: what to send for these keys isn’t known, so they can’t be added.",
                        &[&report_id],
                    ),
                    None,
                    "dim-label",
                ),
            };
            let row = adw::SwitchRow::builder()
                .title(escaped(&title))
                .subtitle(escaped(&subtitle))
                .active(setting.is_on)
                .sensitive(setting.availability != ExtensionAvailability::Unavailable)
                .build();
            if let Some(icon) = icon {
                let image = gtk::Image::from_icon_name(icon);
                image.add_css_class(style);
                row.add_prefix(&image);
            }
            let (editor, id, kind) = (self.editor.clone(), id.to_owned(), setting.kind);
            row.connect_active_notify(move |row| editor.set_extension(kind, row.is_active(), &id));
            group.add(&row);
        }
        group
    }

    fn communication(&self, id: &str, communication: &CommunicationState, can_change: bool) -> adw::PreferencesGroup {
        let group = adw::PreferencesGroup::builder()
            .title(escaped(&t("Communication")))
            .description(escaped(&t(
                "If keys don’t read or save right, try another. While the keyboard is connected, changing this reads it again.",
            )))
            .build();
        let mut first: Option<gtk::CheckButton> = None;
        for choice in CommunicationChoice::ALL {
            let check =
                gtk::CheckButton::builder().active(choice == communication.choice).valign(gtk::Align::Center).build();
            if let Some(first) = &first {
                check.set_group(Some(first));
            } else {
                first = Some(check.clone());
            }
            let row = adw::ActionRow::builder()
                .title(escaped(&communication_title(choice)))
                .subtitle(escaped(&communication_detail(choice)))
                .activatable_widget(&check)
                .sensitive(can_change)
                .build();
            row.add_prefix(&check);
            let (editor, id) = (self.editor.clone(), id.to_owned());
            check.connect_toggled(move |check| {
                if !check.is_active() {
                    return;
                }
                let (editor, id) = (editor.clone(), id.clone());
                glib::spawn_future_local(async move { editor.set_communication(choice, &id).await });
            });
            group.add(&row);
        }
        if let Some((status, is_guess)) = communication_status(communication) {
            let label = gtk::Label::builder().label(status).xalign(0.0).wrap(true).margin_top(6).build();
            label.add_css_class("caption");
            label.add_css_class(if is_guess { "warning" } else { "dim-label" });
            group.add(&label);
        }
        group
    }
}

/// "1189:8890 · Report ID 3", "1189:8840 · Keys: 3 · Knobs: 1 · Type 77" — and whether it is connected, or the simulated
/// keyboard.
fn title(keyboard: &KeyboardSettings) -> String {
    let detail = match &keyboard.kind {
        KeyboardSettingsKind::K8890 { report_id, .. } => tf("Report ID %lld", &[report_id]),
        KeyboardSettingsKind::Identified { keys, knobs, kind, .. } => {
            tf("Keys: %lld · Knobs: %lld · Type %lld", &[keys, knobs, kind])
        }
    };
    let model = tf("%@ · %@", &[&keyboard.usb, &detail]);
    if keyboard.is_simulated {
        tf("%@ (Simulator)", &[&model])
    } else if keyboard.is_connected {
        tf("%@ (Connected)", &[&model])
    } else {
        model
    }
}

fn escaped(text: &str) -> String {
    glib::markup_escape_text(text).to_string()
}
