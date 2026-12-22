//! Preferences ▸ Keyboards and the communication line of Keyboard Information: each keyboard's options. A simulated
//! keyboard is listed apart from a real one of the same model, with options of its own that are never saved.

use std::collections::HashMap;

use domain::ports::KeyboardOptionsRepository;
use domain::{
    Availability, CommandSet, FormatSettlement, K8890Extension, KeyboardIdentification, KeyboardModel, KeyboardOptions,
    RecordFormat, RecordFormatChoice,
};

use crate::editor::EditorModel;
use crate::state::PendingSwitch;

/// How the app talks to a 884x keyboard that answers identification, as the user picks it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CommunicationChoice {
    /// By the keyboard's type; a type the app hasn't been tried on is asked in both formats.
    Automatic,
    Legacy,
    Standard,
}

impl CommunicationChoice {
    pub const ALL: [Self; 3] = [Self::Automatic, Self::Legacy, Self::Standard];

    fn of(choice: RecordFormatChoice) -> Self {
        match choice {
            RecordFormatChoice::Automatic => Self::Automatic,
            RecordFormatChoice::Legacy => Self::Legacy,
            RecordFormatChoice::Standard => Self::Standard,
        }
    }

    fn record_format(self) -> RecordFormatChoice {
        match self {
            Self::Automatic => RecordFormatChoice::Automatic,
            Self::Legacy => RecordFormatChoice::Legacy,
            Self::Standard => RecordFormatChoice::Standard,
        }
    }
}

/// The records a keyboard is talked to in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CommunicationFormat {
    Standard,
    Legacy,
}

/// How the format in use was settled.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CommunicationSettlement {
    /// By its type, which the app knows.
    ByType,
    /// As the user picked.
    Chosen,
    /// It answered a read in this format.
    Answered,
    /// It answered a read in neither format; this is what its type suggests.
    Unanswered,
}

/// How the app talks to a 884x keyboard that answers: what the user picked and, while it is connected, what is in use
/// and how that was settled.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CommunicationState {
    pub choice: CommunicationChoice,
    /// `None` while the keyboard isn't connected.
    pub in_use: Option<CommunicationFormat>,
    pub settlement: Option<CommunicationSettlement>,
}

impl CommunicationState {
    pub(crate) fn of(choice: RecordFormatChoice, identification: Option<&KeyboardIdentification>) -> Self {
        let in_use = match identification.map(|identification| identification.commands) {
            Some(CommandSet::Records(RecordFormat::Standard)) => Some(CommunicationFormat::Standard),
            Some(CommandSet::Records(RecordFormat::Legacy)) => Some(CommunicationFormat::Legacy),
            _ => None,
        };
        let settlement = in_use.and(identification).map(|identification| match identification.settlement {
            FormatSettlement::ByType => CommunicationSettlement::ByType,
            FormatSettlement::Chosen => CommunicationSettlement::Chosen,
            FormatSettlement::Answered => CommunicationSettlement::Answered,
            FormatSettlement::Unanswered => CommunicationSettlement::Unanswered,
        });
        Self { choice: CommunicationChoice::of(choice), in_use, settlement }
    }
}

/// What the 1189:8890 can be given beyond its vendor tool.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum KeyExtension {
    /// F13–F24.
    FunctionKeys,
    /// The other fifteen media keys.
    MediaKeys,
}

impl KeyExtension {
    fn of(extension: K8890Extension) -> Self {
        match extension {
            K8890Extension::FunctionKeys => Self::FunctionKeys,
            K8890Extension::MediaKeys => Self::MediaKeys,
        }
    }

    fn domain(self) -> K8890Extension {
        match self {
            Self::FunctionKeys => K8890Extension::FunctionKeys,
            Self::MediaKeys => K8890Extension::MediaKeys,
        }
    }
}

/// Whether an extension was seen to work on a keyboard of the report ID.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ExtensionAvailability {
    Tested,
    /// It can be written, but nobody has seen it work on the report ID: it comes with a warning.
    Untested,
    /// What to write isn't known: it can't be turned on.
    Unavailable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ExtensionSetting {
    pub kind: KeyExtension,
    pub is_on: bool,
    pub availability: ExtensionAvailability,
}

/// What a keyboard in Preferences ▸ Keyboards is, and its options.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum KeyboardSettingsKind {
    K8890 { report_id: u8, prevents_lighting_key_repeat: bool, extensions: Vec<ExtensionSetting> },
    Identified { keys: u8, knobs: u8, kind: u8, communication: CommunicationState },
}

/// One keyboard's options in Preferences ▸ Keyboards: a keyboard connected before, or the one connected now.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct KeyboardSettings {
    /// Which keyboard it is (its storage key, after "simulator:" for a simulated one).
    pub id: String,
    /// "1189:8890".
    pub usb: String,
    pub kind: KeyboardSettingsKind,
    pub is_connected: bool,
    /// A simulated keyboard, whose options are its own and kept only while the app runs.
    pub is_simulated: bool,
}

impl KeyboardSettings {
    const SIMULATOR_PREFIX: &str = "simulator:";

    fn of(target: OptionsTarget, options: &KeyboardOptions, connected: Option<&KeyboardIdentification>) -> Self {
        let kind = match target.model {
            KeyboardModel::K8890 { report_id, .. } => KeyboardSettingsKind::K8890 {
                report_id,
                prevents_lighting_key_repeat: options.prevents_lighting_key_repeat,
                extensions: K8890Extension::ALL
                    .into_iter()
                    .map(|extension| {
                        let availability = extension.availability(report_id);
                        ExtensionSetting {
                            kind: KeyExtension::of(extension),
                            is_on: availability != Availability::Unavailable && options.is_on(extension),
                            availability: match availability {
                                Availability::Tested => ExtensionAvailability::Tested,
                                Availability::Untested => ExtensionAvailability::Untested,
                                Availability::Unavailable => ExtensionAvailability::Unavailable,
                            },
                        }
                    })
                    .collect(),
            },
            KeyboardModel::Identified { identity, .. } => KeyboardSettingsKind::Identified {
                keys: identity.key_count,
                knobs: identity.knob_count,
                kind: identity.kind,
                communication: CommunicationState::of(options.record_format, connected),
            },
            // Not listed: nothing applies (`KeyboardModel::has_options`).
            KeyboardModel::Unidentified { .. } => KeyboardSettingsKind::Identified {
                keys: 0,
                knobs: 0,
                kind: 0,
                communication: CommunicationState::of(RecordFormatChoice::Automatic, None),
            },
        };
        Self {
            id: target.id(),
            usb: target.model.usb().to_string(),
            kind,
            is_connected: connected.is_some(),
            is_simulated: target.is_simulated,
        }
    }
}

/// A keyboard whose options Preferences shows: a real one, or the simulated one connected.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct OptionsTarget {
    model: KeyboardModel,
    is_simulated: bool,
}

impl OptionsTarget {
    fn id(&self) -> String {
        let key = self.model.storage_key();
        if self.is_simulated { format!("{}{key}", KeyboardSettings::SIMULATOR_PREFIX) } else { key }
    }

    /// By model, the real keyboard before the simulated one.
    fn order(&self) -> (KeyboardModel, bool) {
        (self.model, self.is_simulated)
    }
}

/// A simulated keyboard's options as the identification reads them: what was set for it, or what it starts with.
pub(crate) struct SimulatorOptions(pub(crate) HashMap<KeyboardModel, KeyboardOptions>);

impl KeyboardOptionsRepository for SimulatorOptions {
    fn options(&self, model: &KeyboardModel) -> KeyboardOptions {
        self.0.get(model).copied().unwrap_or_else(|| KeyboardOptions::defaults(model))
    }

    fn save(&self, _options: &KeyboardOptions, _model: &KeyboardModel) {}

    fn known_models(&self) -> Vec<KeyboardModel> {
        vec![]
    }

    fn remember(&self, _model: &KeyboardModel) {}
}

impl EditorModel {
    /// The keyboards connected before, and the one connected now, each with its options — keyboards nothing applies to
    /// left out.
    pub fn keyboard_settings(&self) -> Vec<KeyboardSettings> {
        let state = self.state();
        let current = self.current_target();
        let mut targets: Vec<OptionsTarget> =
            state.known_models.iter().map(|model| OptionsTarget { model: *model, is_simulated: false }).collect();
        if let Some(current) = current.filter(|current| current.model.has_options() && !targets.contains(current)) {
            targets.push(current);
        }
        targets.sort_by_key(OptionsTarget::order);
        targets
            .into_iter()
            .map(|target| {
                let connected = (Some(target) == current).then_some(state.identification.as_ref()).flatten();
                KeyboardSettings::of(target, &self.target_options(target), connected)
            })
            .collect()
    }

    /// Whether the way of talking to the connected keyboard can change now — not while the app identifies, reads or
    /// saves it.
    pub fn can_change_communication(&self) -> bool {
        self.state().activity.is_none()
    }

    /// Talks to the keyboard `id` ([`KeyboardSettings::id`]) as `choice` says. The connected keyboard is read again at
    /// once — after asking, when that would drop changes not saved ([`pending_switch`](Self::pending_switch)).
    pub async fn set_communication(&self, choice: CommunicationChoice, id: &str) {
        let Some(target) = self.target(id) else { return };
        if !matches!(target.model, KeyboardModel::Identified { .. }) {
            return;
        }
        let mut options = self.target_options(target);
        if options.record_format == choice.record_format() {
            return;
        }
        if Some(target) == self.current_target() {
            if !self.can_change_communication() {
                return;
            }
            if self.state().has_changes_to_lose() {
                self.update(|state| state.pending_switch = Some(PendingSwitch::Communication(choice)));
            } else {
                self.apply_communication(choice).await;
            }
        } else {
            options.record_format = choice.record_format();
            self.set_target_options(&options, target);
        }
    }

    /// The communication of the connected keyboard, from Keyboard Information.
    pub async fn set_current_communication(&self, choice: CommunicationChoice) {
        let Some(current) = self.current_target() else { return };
        self.set_communication(choice, &current.id()).await;
    }

    /// Turns the 1189:8890's lighting workaround on or off for the keyboard `id`.
    pub fn set_prevents_lighting_key_repeat(&self, on: bool, id: &str) {
        let Some(target) = self.target(id).filter(|target| matches!(target.model, KeyboardModel::K8890 { .. })) else {
            return;
        };
        let mut options = self.target_options(target);
        options.prevents_lighting_key_repeat = on;
        self.set_target_options(&options, target);
    }

    /// Turns one of the 1189:8890's extensions on or off for the keyboard `id` — not one its report ID can't take.
    pub fn set_extension(&self, kind: KeyExtension, on: bool, id: &str) {
        let Some(target) = self.target(id) else { return };
        let KeyboardModel::K8890 { report_id, .. } = target.model else { return };
        if kind.domain().availability(report_id) == Availability::Unavailable {
            return;
        }
        let mut options = self.target_options(target);
        options.set(kind.domain(), on);
        self.set_target_options(&options, target);
    }

    /// Whether a lighting save to the connected 1189:8890 ends with the save that stops its key repeat — read at every
    /// write, so a change in Preferences applies at once.
    pub fn prevents_lighting_key_repeat(&self) -> bool {
        self.state().current_options().is_none_or(|options| options.prevents_lighting_key_repeat)
    }

    // Which options

    /// The connected keyboard, once it is identified.
    fn current_target(&self) -> Option<OptionsTarget> {
        let state = self.state();
        state.current_model().map(|model| OptionsTarget { model, is_simulated: state.source.is_simulated() })
    }

    /// The keyboard a settings ID names — a simulated one only while it is connected.
    fn target(&self, id: &str) -> Option<OptionsTarget> {
        match id.strip_prefix(KeyboardSettings::SIMULATOR_PREFIX) {
            None => KeyboardModel::from_storage_key(id).map(|model| OptionsTarget { model, is_simulated: false }),
            Some(key) => {
                let target =
                    KeyboardModel::from_storage_key(key).map(|model| OptionsTarget { model, is_simulated: true });
                target.filter(|target| Some(*target) == self.current_target())
            }
        }
    }

    fn target_options(&self, target: OptionsTarget) -> KeyboardOptions {
        if target.is_simulated {
            let state = self.state();
            state
                .simulator_options
                .get(&target.model)
                .copied()
                .unwrap_or_else(|| KeyboardOptions::defaults(&target.model))
        } else {
            self.options_of(&target.model)
        }
    }

    fn set_target_options(&self, options: &KeyboardOptions, target: OptionsTarget) {
        if Some(target) == self.current_target() {
            self.set_current_options(options);
        } else if !target.is_simulated {
            self.set_options(options, &target.model);
        }
    }

    /// The options kept for `model`, or what it starts with.
    pub(crate) fn options_of(&self, model: &KeyboardModel) -> KeyboardOptions {
        if let Some(options) = self.state().model_options.get(model) {
            return *options;
        }
        self.deps.keyboard_options.as_ref().map_or_else(|| KeyboardOptions::defaults(model), |kept| kept.options(model))
    }

    /// Keeps `options` for `model`; the connected keyboard's capabilities follow at once.
    fn set_options(&self, options: &KeyboardOptions, model: &KeyboardModel) {
        let kept = match &self.deps.keyboard_options {
            Some(repository) => {
                repository.save(options, model);
                repository.options(model)
            }
            None => *options,
        };
        self.update(|state| {
            state.model_options.insert(*model, kept);
        });
    }

    /// Keeps `options` for the connected keyboard — for a simulated one, only while the app runs and apart from a
    /// real keyboard's, so trying a setting on the simulator changes no keyboard's.
    pub(crate) fn set_current_options(&self, options: &KeyboardOptions) {
        let Some(target) = self.current_target() else { return };
        if target.is_simulated {
            self.update(|state| {
                state.simulator_options.insert(target.model, *options);
            });
        } else {
            self.set_options(options, &target.model);
        }
    }

    /// Talks to the connected keyboard as `choice` says from now on: identifies it again, which settles the format,
    /// and reads it in that.
    pub(crate) async fn apply_communication(&self, choice: CommunicationChoice) {
        let Some(current) = self.current_target() else { return };
        if !matches!(current.model, KeyboardModel::Identified { .. }) || self.state().activity.is_some() {
            return;
        }
        let mut options = self.target_options(current);
        options.record_format = choice.record_format();
        self.set_current_options(&options);
        self.update(|state| {
            state.identification = None;
            state.selection = None;
            state.group.clear();
            state.drag = None;
        });
        self.identify().await;
    }
}
