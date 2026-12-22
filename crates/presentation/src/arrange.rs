//! Dragging over the keyboard: a rectangle from an empty place chooses the controls it touches; a control dragged onto
//! another trades actions with it, and controls chosen together move together, those they cover filling the places
//! they left. Points are in the drawing's space ([`KeyboardDrawing`](crate::KeyboardDrawing)), as the keyboard is drawn
//! — turned.

use std::collections::{BTreeSet, HashMap};

use domain::usecases::{EditOutcome, RearrangeUseCase};
use domain::{ControlId, KeyboardLayout};

use crate::drawing::{LayoutGeometry, LayoutRect};
use crate::editor::{EditorModel, State};
use crate::state::Notice;

/// A point in a layout's drawing space.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LayoutPoint {
    pub x: f64,
    pub y: f64,
}

impl LayoutPoint {
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
}

/// What is being dragged over the keyboard.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum CanvasDrag {
    /// A rectangle that chooses the controls it touches, from `start` to the pointer.
    Marquee { start: LayoutPoint, current: LayoutPoint },
    /// Controls moved by dragging `anchor` from `start`; `moves` is what dropping them now would do — each control to
    /// the control it takes its action from — or `None` when they can't land there.
    Moving {
        controls: BTreeSet<ControlId>,
        anchor: ControlId,
        start: LayoutPoint,
        current: LayoutPoint,
        moves: Option<HashMap<ControlId, ControlId>>,
    },
}

impl State {
    /// Where each control is drawn, turned the way the keyboard sits.
    pub(crate) fn drawn_geometry(&self) -> Option<LayoutGeometry> {
        let resolved = self.resolved_layout.as_ref()?;
        Some(LayoutGeometry::of(&resolved.layout)?.rotated(resolved.rotation))
    }
}

impl EditorModel {
    /// How many controls are chosen together — nought or one when there is no group.
    pub fn group_count(&self) -> usize {
        self.state().group.len()
    }

    pub fn drag_began(&self, point: LayoutPoint) {
        self.update(|state| {
            let (true, Some(geometry)) = (state.is_ready(), state.drawn_geometry()) else { return };
            let layout = state.resolved_layout.as_ref().map(|resolved| &resolved.layout);
            if let Some(control) = control_at(point, &geometry, layout) {
                let controls = if state.group.contains(&control) && state.group.len() > 1 {
                    state.group.clone()
                } else {
                    BTreeSet::from([control])
                };
                if controls.len() == 1 {
                    state.selection = Some(control);
                    state.group.clear();
                }
                state.drag =
                    Some(CanvasDrag::Moving { controls, anchor: control, start: point, current: point, moves: None });
            } else {
                state.group.clear();
                state.drag = Some(CanvasDrag::Marquee { start: point, current: point });
            }
        });
    }

    pub fn drag_moved(&self, point: LayoutPoint) {
        self.update(|state| drag_moved(state, point));
    }

    pub fn drag_ended(&self, point: LayoutPoint) {
        self.update(|state| {
            drag_moved(state, point);
            let Some(drag) = state.drag.take() else { return };
            match drag {
                CanvasDrag::Marquee { .. } => {
                    // One control chosen is the selection; several are a group, and none is selected.
                    if state.group.len() == 1 {
                        state.selection = state.group.pop_first();
                    } else if state.group.len() > 1 {
                        state.selection = None;
                    }
                }
                CanvasDrag::Moving { controls, anchor, moves, .. } => {
                    let (Some(geometry), Some(resolved)) = (state.drawn_geometry(), state.resolved_layout.as_ref())
                    else {
                        return;
                    };
                    let Some(target) = control_at(point, &geometry, Some(&resolved.layout)) else { return };
                    if target == anchor {
                        return;
                    }
                    let (Some(moves), true, Some(capabilities)) = (moves, state.is_ready(), state.capabilities())
                    else {
                        state.show(Notice::CannotMoveThere);
                        return;
                    };
                    let layer = state.layer;
                    let outcome = RearrangeUseCase.execute(&moves, &mut state.configuration, layer, &capabilities);
                    state.report(outcome);
                    if outcome != EditOutcome::Applied {
                        return;
                    }
                    // The selection follows what was moved.
                    let landed: BTreeSet<ControlId> = moves
                        .iter()
                        .filter(|(_, source)| controls.contains(source))
                        .map(|(control, _)| *control)
                        .collect();
                    if controls.len() == 1 {
                        state.selection = landed.first().copied();
                    } else {
                        state.group = landed;
                    }
                }
            }
        });
    }

    pub fn drag_cancelled(&self) {
        self.update(|state| {
            if matches!(state.drag, Some(CanvasDrag::Marquee { .. })) {
                state.group.clear();
            }
            state.drag = None;
        });
    }

    /// Chooses no controls together.
    pub fn clear_group(&self) {
        self.update(|state| state.group.clear());
    }
}

fn drag_moved(state: &mut State, point: LayoutPoint) {
    let (Some(geometry), Some(layout)) =
        (state.drawn_geometry(), state.resolved_layout.as_ref().map(|resolved| resolved.layout.clone()))
    else {
        return;
    };
    match state.drag.take() {
        Some(CanvasDrag::Marquee { start, .. }) => {
            let area = rect(start, point);
            state.group = layout
                .controls
                .iter()
                .copied()
                .filter(|control| geometry.rects.get(control).is_some_and(|rect| intersects(rect, &area)))
                .collect();
            state.drag = Some(CanvasDrag::Marquee { start, current: point });
        }
        Some(CanvasDrag::Moving { controls, anchor, start, .. }) => {
            let moves = control_at(point, &geometry, Some(&layout))
                .filter(|target| *target != anchor)
                .and_then(|target| moves(&controls, anchor, target, &geometry, &layout));
            state.drag = Some(CanvasDrag::Moving { controls, anchor, start, current: point, moves });
        }
        None => {}
    }
}

/// The rectangle with `a` and `b` at opposite corners.
pub(crate) fn rect(a: LayoutPoint, b: LayoutPoint) -> LayoutRect {
    LayoutRect::new(a.x.min(b.x), a.y.min(b.y), (a.x - b.x).abs(), (a.y - b.y).abs())
}

fn intersects(a: &LayoutRect, b: &LayoutRect) -> bool {
    a.x <= b.max_x() && b.x <= a.max_x() && a.y <= b.max_y() && b.y <= a.max_y()
}

/// The control drawn at `point`, a little beyond its edge included — the nearest when two are that close.
pub(crate) fn control_at(
    point: LayoutPoint,
    geometry: &LayoutGeometry,
    layout: Option<&KeyboardLayout>,
) -> Option<ControlId> {
    let controls: Vec<ControlId> =
        layout.map_or_else(|| geometry.rects.keys().copied().collect(), |layout| layout.controls.clone());
    controls
        .into_iter()
        .filter_map(|control| {
            let rect = geometry.rects.get(&control)?;
            let slack = rect.width.min(rect.height) * 0.1;
            let inside = point.x >= rect.x - slack
                && point.x <= rect.max_x() + slack
                && point.y >= rect.y - slack
                && point.y <= rect.max_y() + slack;
            inside.then(|| (control, (point.x - rect.mid_x()).hypot(point.y - rect.mid_y())))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(control, _)| control)
}

/// What dropping `controls`, dragged by `anchor`, onto `target` does: each control moves by the distance from the
/// anchor to the target, onto the control drawn there; the controls they cover take the places they left, in the order
/// the keyboard reads. `None` when one of them lands on nothing, or two on one.
pub(crate) fn moves(
    controls: &BTreeSet<ControlId>,
    anchor: ControlId,
    target: ControlId,
    geometry: &LayoutGeometry,
    layout: &KeyboardLayout,
) -> Option<HashMap<ControlId, ControlId>> {
    let (from, to) = (geometry.rects.get(&anchor)?, geometry.rects.get(&target)?);
    let (dx, dy) = (to.mid_x() - from.mid_x(), to.mid_y() - from.mid_y());
    let mut landing = HashMap::new();
    for control in controls {
        let rect = geometry.rects.get(control)?;
        let spot = control_at(LayoutPoint::new(rect.mid_x() + dx, rect.mid_y() + dy), geometry, Some(layout))?;
        landing.insert(*control, spot);
    }
    let landed: BTreeSet<ControlId> = landing.values().copied().collect();
    if landed.len() != controls.len() {
        return None;
    }
    let order = |control: &ControlId| {
        let rect = geometry.rects.get(control).copied().unwrap_or_default();
        // Rounded, so controls in a row read left to right.
        (rect.mid_y().round() as i64, rect.mid_x().round() as i64)
    };
    let mut left: Vec<ControlId> = controls.difference(&landed).copied().collect();
    let mut covered: Vec<ControlId> = landed.difference(controls).copied().collect();
    left.sort_by_key(order);
    covered.sort_by_key(order);
    let mut moves: HashMap<ControlId, ControlId> = landing.into_iter().map(|(control, spot)| (spot, control)).collect();
    moves.extend(left.into_iter().zip(covered));
    Some(moves)
}
