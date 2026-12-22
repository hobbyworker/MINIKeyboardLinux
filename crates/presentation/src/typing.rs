//! Keys typed on the computer's keyboard while typing is on: each key, with the modifiers held, is added to the
//! selected key as the Keys page's keys add it. Modifiers pressed and let go with no key make the key a modifier key.
//!
//! Keys come as the hardware key codes GTK gives — the kernel's key codes plus 8, on X11 and Wayland alike — which
//! name a place on the keyboard, not a character: the same place a HID usage names, whatever layout the system uses.

use domain::usecases::AppendStrokeUseCase;
use domain::{KeyStroke, Modifiers};

use crate::editor::{EditorModel, State};
use crate::state::Notice;

/// The modifiers held on the computer's keyboard while typing keys: those down now, those pressed since the first went
/// down, and whether a key went down with them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Typing {
    down: Modifiers,
    pressed: Modifiers,
    key_while_held: bool,
}

impl EditorModel {
    /// Whether keys typed on the computer's keyboard go to the selected key.
    pub fn is_typing_keys(&self) -> bool {
        self.state().is_typing_keys
    }

    pub fn set_typing_keys(&self, on: bool) {
        self.update(|state| {
            state.is_typing_keys = on;
            state.typing = Typing::default();
        });
    }

    /// A key went down — `keycode` GTK's hardware key code. Repeats of a key held down are for the caller to drop.
    pub fn typed_key_down(&self, keycode: u32) {
        self.update(|state| {
            if !state.is_typing_keys {
                return;
            }
            let code = keycode.wrapping_sub(8);
            if let Some(modifier) = modifier(code) {
                // The first modifier down starts afresh: a key typed before it was not typed while it was held.
                if state.typing.down.is_empty() {
                    state.typing.key_while_held = false;
                    state.typing.pressed = Modifiers::NONE;
                }
                state.typing.down.insert(modifier);
                state.typing.pressed.insert(modifier);
                return;
            }
            state.typing.key_while_held = true;
            let Some(usage) = usage(code).filter(|usage| state.capabilities().is_some_and(|c| c.takes(*usage))) else {
                state.show(Notice::KeyNotTaken);
                return;
            };
            state.held = Modifiers::NONE;
            let stroke = KeyStroke::new(state.typing.down, usage);
            append(state, stroke);
        });
    }

    /// A key went up. When the last modifier is let go with no key pressed meanwhile, the modifiers pressed make the
    /// key a modifier key.
    pub fn typed_key_up(&self, keycode: u32) {
        self.update(|state| {
            let Some(modifier) = modifier(keycode.wrapping_sub(8)) else { return };
            if !state.is_typing_keys || !state.typing.down.contains(modifier) {
                return;
            }
            state.typing.down = Modifiers::from_bits(state.typing.down.bits() & !modifier.bits());
            if !state.typing.down.is_empty() {
                return;
            }
            let (pressed, key_went) = (state.typing.pressed, state.typing.key_while_held);
            state.typing = Typing::default();
            if pressed.is_empty() || key_went {
                return;
            }
            state.held = Modifiers::NONE;
            append(state, KeyStroke::new(pressed, 0));
        });
    }

    /// The window lost the keyboard: what was held there is let go elsewhere, unseen, so nothing counts as held.
    pub fn typing_interrupted(&self) {
        self.update(|state| state.typing = Typing::default());
    }
}

fn append(state: &mut State, stroke: KeyStroke) {
    if !state.is_ready() {
        return;
    }
    let Some(target) = state.target() else { return };
    let outcome = AppendStrokeUseCase.execute(stroke, &mut state.configuration, &target);
    state.report(outcome);
}

/// The modifier a kernel key code is.
fn modifier(code: u32) -> Option<Modifiers> {
    Some(match code {
        29 => Modifiers::CONTROL,
        42 => Modifiers::SHIFT,
        56 => Modifiers::ALT,
        97 => Modifiers::RIGHT_CONTROL,
        54 => Modifiers::RIGHT_SHIFT,
        100 => Modifiers::RIGHT_ALT,
        125 => Modifiers::SUPER,
        126 => Modifiers::RIGHT_SUPER,
        _ => return None,
    })
}

/// A kernel key code (`KEY_…`) as a HID keyboard usage — the keys the keyboards can be given, and the few beyond
/// them a PC keyboard has, which the keyboards then don't take. Caps Lock is a key here, as on the keyboards.
pub(crate) fn usage(code: u32) -> Option<u8> {
    // KEY_ESC (1) to KEY_KPDOT (83), in order; 0 where there is no usage (the modifiers among them).
    const FIRST: [u8; 83] = [
        0x29, 0x1E, 0x1F, 0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x2D, 0x2E, 0x2A, 0x2B, // Esc … Tab
        0x14, 0x1A, 0x08, 0x15, 0x17, 0x1C, 0x18, 0x0C, 0x12, 0x13, 0x2F, 0x30, 0x28, 0, // Q … Enter, LeftCtrl
        0x04, 0x16, 0x07, 0x09, 0x0A, 0x0B, 0x0D, 0x0E, 0x0F, 0x33, 0x34, 0x35, 0, 0x31, // A … `, LeftShift, \
        0x1D, 0x1B, 0x06, 0x19, 0x05, 0x11, 0x10, 0x36, 0x37, 0x38, 0, 0x55, 0, 0x2C, 0x39, // Z … CapsLock
        0x3A, 0x3B, 0x3C, 0x3D, 0x3E, 0x3F, 0x40, 0x41, 0x42, 0x43, 0x53, 0x47, // F1–F10, NumLock, ScrollLock
        0x5F, 0x60, 0x61, 0x56, 0x5C, 0x5D, 0x5E, 0x57, 0x59, 0x5A, 0x5B, 0x62, 0x63, // the keypad
    ];
    let usage = match code {
        1..=83 => FIRST[code as usize - 1],
        86 => 0x64,                             // the non-US \ and |
        87 => 0x44,                             // F11
        88 => 0x45,                             // F12
        89 => 0x87,                             // Ro
        92 => 0x8A,                             // Henkan
        93 => 0x88,                             // Katakana/Hiragana
        94 => 0x8B,                             // Muhenkan
        96 => 0x58,                             // Keypad Enter
        98 => 0x54,                             // Keypad /
        99 => 0x46,                             // Print Screen
        102 => 0x4A,                            // Home
        103 => 0x52,                            // Up
        104 => 0x4B,                            // Page Up
        105 => 0x50,                            // Left
        106 => 0x4F,                            // Right
        107 => 0x4D,                            // End
        108 => 0x51,                            // Down
        109 => 0x4E,                            // Page Down
        110 => 0x49,                            // Insert
        111 => 0x4C,                            // Delete
        117 => 0x67,                            // Keypad =
        119 => 0x48,                            // Pause
        121 => 0x85,                            // Keypad ,
        122 => 0x90,                            // Hangul
        123 => 0x91,                            // Hanja
        124 => 0x89,                            // Yen
        127 => 0x65,                            // Menu (Compose)
        183..=194 => 0x68 + (code - 183) as u8, // F13–F24
        _ => 0,
    };
    (usage != 0).then_some(usage)
}
