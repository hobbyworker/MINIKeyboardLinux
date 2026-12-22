use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::rc::Rc;

use crate::capabilities::{KeyboardCapabilities, ReadSupport};
use crate::configuration::KeyboardConfiguration;
use crate::connection::{AttachedKeyboards, ConnectedKeyboard, ConnectionState, KeyboardDeviceError};
use crate::keyboards::{
    CommandSet, FormatSettlement, KeyboardFamily, KeyboardIdentification, KeyboardIdentity, RecordFormat, UsbIdentity,
};
use crate::layout::{ControlId, KeyboardLayout};
use crate::lighting::LightingSupport;
use crate::options::{KeyboardModel, KeyboardOptions, RecordFormatChoice};
use crate::ports::{
    DeviceLogRepository, KeyboardConnectionRepository, KeyboardDeviceRepository, KeyboardOptionsRepository,
    KeyboardSourceRepository, ReadAnswer, Updates,
};
use crate::support::{DeviceLogEntry, KeyboardSource};

/// Follows the keyboard as it comes and goes.
#[derive(Clone)]
pub struct ObserveConnectionUseCase {
    repository: Rc<dyn KeyboardConnectionRepository>,
}

impl ObserveConnectionUseCase {
    pub fn new(repository: Rc<dyn KeyboardConnectionRepository>) -> Self {
        Self { repository }
    }

    pub fn execute(&self) -> Box<dyn Updates<ConnectionState>> {
        self.repository.connection_states()
    }
}

/// Follows the supported keyboards plugged in and the one the app opens.
#[derive(Clone)]
pub struct ObserveAttachedKeyboardsUseCase {
    repository: Rc<dyn KeyboardConnectionRepository>,
}

impl ObserveAttachedKeyboardsUseCase {
    pub fn new(repository: Rc<dyn KeyboardConnectionRepository>) -> Self {
        Self { repository }
    }

    pub fn execute(&self) -> Box<dyn Updates<AttachedKeyboards>> {
        self.repository.attached_keyboards()
    }
}

/// Opens another of the keyboards plugged in.
#[derive(Clone)]
pub struct SelectKeyboardUseCase {
    repository: Rc<dyn KeyboardConnectionRepository>,
}

impl SelectKeyboardUseCase {
    pub fn new(repository: Rc<dyn KeyboardConnectionRepository>) -> Self {
        Self { repository }
    }

    pub fn execute(&self, id: &str) {
        self.repository.select_keyboard(id);
    }
}

/// Looks for the keyboard again.
#[derive(Clone)]
pub struct RetryConnectionUseCase {
    repository: Rc<dyn KeyboardConnectionRepository>,
}

impl RetryConnectionUseCase {
    pub fn new(repository: Rc<dyn KeyboardConnectionRepository>) -> Self {
        Self { repository }
    }

    pub fn execute(&self) {
        self.repository.retry();
    }
}

/// Settles the commands a newly connected keyboard takes. The 8890's report ID is in its descriptor, so it is
/// asked nothing; a 884x keyboard is asked who it is, up to `attempts` times, and one that never answers is
/// written in the `FE` form.
///
/// One that answers is talked to in the format the user chose for it ([`KeyboardOptions::record_format`]), or by its
/// type. A type the app hasn't been tried on may not mean what the rule says — a legacy firmware that answers 77 — so
/// the keyboard is asked for a read in the type's format and, when it doesn't answer, in the other; it is talked to in
/// the one it answers. When it answers neither, the type's format stands.
#[derive(Clone)]
pub struct IdentifyKeyboardUseCase {
    repository: Rc<dyn KeyboardDeviceRepository>,
    options: Option<Rc<dyn KeyboardOptionsRepository>>,
    attempts: usize,
}

impl IdentifyKeyboardUseCase {
    pub fn new(repository: Rc<dyn KeyboardDeviceRepository>) -> Self {
        Self::with_attempts(repository, 3)
    }

    pub fn with_attempts(repository: Rc<dyn KeyboardDeviceRepository>, attempts: usize) -> Self {
        Self { repository, options: None, attempts: attempts.max(1) }
    }

    /// With the user's choices of format.
    pub fn with_options(mut self, options: Rc<dyn KeyboardOptionsRepository>) -> Self {
        self.options = Some(options);
        self
    }

    pub async fn execute(&self, keyboard: &ConnectedKeyboard) -> Result<KeyboardIdentification, KeyboardDeviceError> {
        self.execute_with(keyboard, None).await
    }

    /// `options`, when given, says what the user chose in place of the options this was made with — a simulated
    /// keyboard's, kept apart from a real one's.
    pub async fn execute_with(
        &self,
        keyboard: &ConnectedKeyboard,
        options: Option<&dyn KeyboardOptionsRepository>,
    ) -> Result<KeyboardIdentification, KeyboardDeviceError> {
        match keyboard.family {
            KeyboardFamily::K8890 => {
                Ok(KeyboardIdentification::new(CommandSet::Packets { report_id: keyboard.report_id }, None))
            }
            KeyboardFamily::K884x => {
                for _ in 0..self.attempts {
                    match self.repository.ask_identity().await {
                        Ok(Some(identity)) => return self.settle_format(identity, keyboard.usb, options).await,
                        Ok(None) | Err(KeyboardDeviceError::InvalidReply) => continue,
                        Err(error) => return Err(error),
                    }
                }
                Ok(KeyboardIdentification::new(CommandSet::Records(RecordFormat::Unidentified), None))
            }
        }
    }

    async fn settle_format(
        &self,
        identity: KeyboardIdentity,
        usb: UsbIdentity,
        options: Option<&dyn KeyboardOptionsRepository>,
    ) -> Result<KeyboardIdentification, KeyboardDeviceError> {
        let model = KeyboardModel::Identified { usb, identity };
        let choice = options
            .or(self.options.as_deref())
            .map_or(RecordFormatChoice::Automatic, |options| options.options(&model).record_format);
        let settled = |format, settlement| {
            Ok(KeyboardIdentification::settled(CommandSet::Records(format), Some(identity), settlement))
        };
        match choice {
            RecordFormatChoice::Legacy => settled(RecordFormat::Legacy, FormatSettlement::Chosen),
            RecordFormatChoice::Standard => settled(RecordFormat::Standard, FormatSettlement::Chosen),
            RecordFormatChoice::Automatic if identity.is_known_kind() => {
                settled(identity.record_format(), FormatSettlement::ByType)
            }
            RecordFormatChoice::Automatic => {
                // The 514C:8850 answers part of the legacy read too, though it takes standard records: a part doesn't
                // settle the format until the other one has been asked.
                let mut best = (identity.record_format(), 0);
                for format in [identity.record_format(), identity.other_record_format()] {
                    let answer = self.answer(format).await?;
                    if answer.is_whole {
                        return settled(format, FormatSettlement::Answered);
                    }
                    if answer.records > best.1 {
                        best = (format, answer.records);
                    }
                }
                let answered = if best.1 > 0 { FormatSettlement::Answered } else { FormatSettlement::Unanswered };
                settled(best.0, answered)
            }
        }
    }

    /// A keyboard that answers nothing, or nothing readable, doesn't take the format; one that can't be written to
    /// can't be identified either.
    async fn answer(&self, format: RecordFormat) -> Result<ReadAnswer, KeyboardDeviceError> {
        match self.repository.read_answer(format).await {
            Err(KeyboardDeviceError::NoReply | KeyboardDeviceError::InvalidReply) => Ok(ReadAnswer::NOTHING),
            answer => answer,
        }
    }
}

/// Each keyboard's options, and the keyboards whose options can be set: those connected before.
#[derive(Clone)]
pub struct KeyboardOptionsUseCase {
    repository: Rc<dyn KeyboardOptionsRepository>,
}

impl KeyboardOptionsUseCase {
    pub fn new(repository: Rc<dyn KeyboardOptionsRepository>) -> Self {
        Self { repository }
    }

    pub fn options(&self, model: &KeyboardModel) -> KeyboardOptions {
        self.repository.options(model)
    }

    pub fn save(&self, options: &KeyboardOptions, model: &KeyboardModel) {
        self.repository.save(options, model);
    }

    /// The keyboards connected before that have options, in order ([`KeyboardModel`]'s `Ord`).
    pub fn known_models(&self) -> Vec<KeyboardModel> {
        let mut models: Vec<_> =
            self.repository.known_models().into_iter().filter(KeyboardModel::has_options).collect();
        models.sort();
        models.dedup();
        models
    }

    /// A keyboard on USB has been connected and identified. A simulated one isn't kept.
    pub fn remember(&self, model: &KeyboardModel) {
        if model.has_options() {
            self.repository.remember(model);
        }
    }
}

/// What reading left: the configuration with every layer that arrived, the controls whose answers didn't, and
/// why it stopped, if it did.
#[derive(Clone, Debug)]
pub struct ReadOutcome {
    pub configuration: KeyboardConfiguration,
    /// The layout's controls that weren't read, by layer — only layers with some; empty when everything came.
    pub unread: BTreeMap<usize, BTreeSet<ControlId>>,
    pub error: Option<KeyboardDeviceError>,
}

/// Reads what the keyboard holds into a configuration: every layer's actions and, on the standard format,
/// every layer's lights. Controls whose answers don't come are left as they were, and the read goes on to the
/// next layer; an error ends it, with the layers read before applied.
#[derive(Clone)]
pub struct ReadKeyboardUseCase {
    repository: Rc<dyn KeyboardDeviceRepository>,
}

impl ReadKeyboardUseCase {
    pub fn new(repository: Rc<dyn KeyboardDeviceRepository>) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        configuration: KeyboardConfiguration,
        capabilities: KeyboardCapabilities,
        layout: &KeyboardLayout,
    ) -> ReadOutcome {
        let format = match capabilities.commands {
            CommandSet::Records(format) if capabilities.reading() != ReadSupport::Never => format,
            _ => {
                let error = Some(KeyboardDeviceError::Unsupported);
                return ReadOutcome { configuration, unread: BTreeMap::new(), error };
            }
        };
        let mut updated = configuration;
        let mut unread = BTreeMap::new();
        let error = async {
            for layer in 0..updated.layer_count() {
                let read = self.repository.read_actions(layer, format, layout).await?;
                updated.apply_read(read.actions, layer);
                if !read.unread.is_empty() {
                    unread.insert(layer, read.unread);
                }
            }
            if matches!(capabilities.lighting(), LightingSupport::PerKeyColor { .. }) {
                for layer in 0..updated.layer_count() {
                    let lighting = self.repository.read_lighting(layer).await?;
                    updated.apply_read_lighting(lighting, layer);
                }
            }
            Ok::<(), KeyboardDeviceError>(())
        }
        .await
        .err();
        ReadOutcome { configuration: updated, unread, error }
    }
}

/// What saving came to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SaveOutcome {
    /// Written, and what reading it back found. Every change is marked saved but those that read back otherwise.
    Saved(KeyboardConfiguration, SaveCheck),
    NothingToSave,
}

/// What reading back after a save found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SaveCheck {
    /// The keyboard doesn't read back.
    NotChecked,
    /// Everything written reads back as the keyboard's records hold it.
    Matched,
    /// The keyboard holds these otherwise: controls by layer, and the layers whose lights differ.
    Differs { controls: BTreeMap<usize, BTreeSet<ControlId>>, lighting: BTreeSet<usize> },
    /// Nothing differs, but something written couldn't be read back to compare.
    CouldNotCheck,
}

/// Writes what changed, then reads it back on a keyboard that reads back. On a failed write the changes stay
/// marked, so saving can be tried again; changes the keyboard holds otherwise than written stay marked too.
#[derive(Clone)]
pub struct SaveKeyboardUseCase {
    repository: Rc<dyn KeyboardDeviceRepository>,
}

impl SaveKeyboardUseCase {
    pub fn new(repository: Rc<dyn KeyboardDeviceRepository>) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        configuration: &KeyboardConfiguration,
        capabilities: KeyboardCapabilities,
        layout: &KeyboardLayout,
    ) -> Result<SaveOutcome, KeyboardDeviceError> {
        if !configuration.has_unsaved_changes() {
            return Ok(SaveOutcome::NothingToSave);
        }
        self.repository.write(configuration, capabilities.commands, layout).await?;
        let check = self.check(configuration, capabilities, layout).await;
        let mut saved = configuration.clone();
        match &check {
            SaveCheck::Differs { controls, lighting } => saved.mark_saved_except(controls, lighting),
            SaveCheck::NotChecked | SaveCheck::Matched | SaveCheck::CouldNotCheck => saved.mark_saved(),
        }
        Ok(SaveOutcome::Saved(saved, check))
    }

    /// Reads back the layers written, on a keyboard of the standard or legacy format: each changed control against
    /// its action as the keyboard's records hold it, and — where the keyboard reads lights back — each changed
    /// layer's lights. A layer whose read fails can't be told; a control outside the read isn't compared. With
    /// nothing to compare, it matches.
    async fn check(
        &self,
        configuration: &KeyboardConfiguration,
        capabilities: KeyboardCapabilities,
        layout: &KeyboardLayout,
    ) -> SaveCheck {
        let CommandSet::Records(format @ (RecordFormat::Standard | RecordFormat::Legacy)) = capabilities.commands
        else {
            return SaveCheck::NotChecked;
        };
        if capabilities.reading() == ReadSupport::Never {
            return SaveCheck::NotChecked;
        }
        let mut controls: BTreeMap<usize, BTreeSet<ControlId>> = BTreeMap::new();
        let mut lighting = BTreeSet::new();
        let mut unchecked = false;
        for (index, layer) in configuration.layers().iter().enumerate() {
            // Only the layout's controls were written.
            let changed: Vec<ControlId> =
                layer.changed_controls().iter().copied().filter(|control| layout.has(*control)).collect();
            if changed.is_empty() {
                continue;
            }
            let Ok(read) = self.repository.read_actions(index, format, layout).await else {
                unchecked = true;
                continue;
            };
            for control in changed {
                let read_back = read.actions.get(&control);
                if read_back.is_none() && !read.unread.contains(&control) {
                    continue;
                }
                let expected =
                    configuration.action(control, index).and_then(|action| self.repository.stored_form(action, format));
                match (expected, read_back) {
                    (Some(expected), Some(read_back)) if *read_back != expected => {
                        controls.entry(index).or_default().insert(control);
                    }
                    (Some(_), Some(_)) => {}
                    // Unread, or not a form the records can hold.
                    _ => unchecked = true,
                }
            }
        }
        if matches!(capabilities.lighting(), LightingSupport::PerKeyColor { .. }) {
            for (index, layer) in configuration.layers().iter().enumerate() {
                let Some(written) = configuration.lighting(index).filter(|_| layer.lighting_changed()) else {
                    continue;
                };
                match self.repository.read_lighting(index).await {
                    Ok(read) if read == *written => {}
                    Ok(_) => {
                        lighting.insert(index);
                    }
                    Err(_) => unchecked = true,
                }
            }
        }
        if !controls.is_empty() || !lighting.is_empty() {
            SaveCheck::Differs { controls, lighting }
        } else if unchecked {
            SaveCheck::CouldNotCheck
        } else {
            SaveCheck::Matched
        }
    }
}

/// The device log.
#[derive(Clone)]
pub struct DeviceLogUseCase {
    repository: Rc<dyn DeviceLogRepository>,
}

impl DeviceLogUseCase {
    pub fn new(repository: Rc<dyn DeviceLogRepository>) -> Self {
        Self { repository }
    }

    pub fn entries(&self) -> Box<dyn Updates<Vec<DeviceLogEntry>>> {
        self.repository.entries()
    }

    pub fn clear(&self) {
        self.repository.clear();
    }
}

/// Switches between the keyboard on USB and a simulated one.
#[derive(Clone)]
pub struct KeyboardSourceUseCase {
    repository: Rc<dyn KeyboardSourceRepository>,
}

impl KeyboardSourceUseCase {
    pub fn new(repository: Rc<dyn KeyboardSourceRepository>) -> Self {
        Self { repository }
    }

    pub fn current(&self) -> KeyboardSource {
        self.repository.current()
    }

    pub fn select(&self, source: KeyboardSource) {
        self.repository.select(source);
    }
}

macro_rules! opaque_debug {
    ($($name:ident),*) => {$(
        impl fmt::Debug for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.debug_struct(stringify!($name)).finish_non_exhaustive()
            }
        }
    )*};
}

opaque_debug!(
    ObserveConnectionUseCase,
    ObserveAttachedKeyboardsUseCase,
    SelectKeyboardUseCase,
    RetryConnectionUseCase,
    IdentifyKeyboardUseCase,
    KeyboardOptionsUseCase,
    ReadKeyboardUseCase,
    SaveKeyboardUseCase,
    DeviceLogUseCase,
    KeyboardSourceUseCase
);
