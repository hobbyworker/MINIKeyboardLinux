//! What the user does with a keyboard, as rules over the ports.

mod device;
mod editing;
mod layout;

pub use device::{
    DeviceLogUseCase, IdentifyKeyboardUseCase, KeyboardOptionsUseCase, KeyboardSourceUseCase,
    ObserveAttachedKeyboardsUseCase, ObserveConnectionUseCase, ReadKeyboardUseCase, ReadOutcome,
    RetryConnectionUseCase, SaveCheck, SaveKeyboardUseCase, SaveOutcome, SelectKeyboardUseCase,
};
pub use editing::{
    AppendStrokeUseCase, ClearUseCase, EditOutcome, EditTarget, RearrangeUseCase, RemoveLastStrokeUseCase,
    SetActionUseCase, SetKeyDelayUseCase, SetLightingUseCase, SetPressDelayUseCase,
};
pub use layout::{ChooseLayoutUseCase, ResolveLayoutUseCase};
