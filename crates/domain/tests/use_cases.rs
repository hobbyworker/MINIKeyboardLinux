use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};
use std::rc::Rc;

use futures_executor::block_on;

use domain::ports::{KeyboardDeviceRepository, LayerActions, LayerRead, LocalFuture, ReadAnswer};
use domain::usecases::*;
use domain::*;

const KEY1: ControlId = ControlId::Key(1);

fn target(commands: CommandSet, control: Option<ControlId>, layer: usize) -> EditTarget {
    EditTarget { capabilities: KeyboardCapabilities::new(commands), layer, control }
}

fn key1(commands: CommandSet) -> EditTarget {
    target(commands, Some(KEY1), 0)
}

const K8890: CommandSet = CommandSet::Packets { report_id: 3 };
const STANDARD: CommandSet = CommandSet::Records(RecordFormat::Standard);
const LEGACY: CommandSet = CommandSet::Records(RecordFormat::Legacy);

fn keys(strokes: Vec<KeyStroke>) -> KeyAction {
    KeyAction::Keys(KeyMacro::new(strokes))
}

#[test]
fn presses_add_up() {
    let mut configuration = KeyboardConfiguration::new(3);
    let target = key1(STANDARD);
    assert_eq!(
        AppendStrokeUseCase.execute(KeyStroke::new(Modifiers::SUPER, 0x06), &mut configuration, &target),
        EditOutcome::Applied
    );
    assert_eq!(AppendStrokeUseCase.execute(KeyStroke::key(0x28), &mut configuration, &target), EditOutcome::Applied);
    assert_eq!(
        configuration.action(KEY1, 0),
        Some(&keys(vec![KeyStroke::new(Modifiers::SUPER, 0x06), KeyStroke::key(0x28)]))
    );
    assert!(configuration.is_changed(KEY1, 0));
    assert_eq!(configuration.action(KEY1, 1), None);
}

#[test]
fn nothing_without_a_selection() {
    let mut configuration = KeyboardConfiguration::new(3);
    let target = target(STANDARD, None, 0);
    assert_eq!(
        AppendStrokeUseCase.execute(KeyStroke::key(0x04), &mut configuration, &target),
        EditOutcome::NeedsSelection
    );
    assert!(!configuration.has_unsaved_changes());
}

/// Modifiers alone make a key a modifier key; a key pressed next takes them, as the vendor tools' modifier
/// buttons work.
#[test]
fn modifiers_alone() {
    let mut configuration = KeyboardConfiguration::new(3);
    let target = key1(K8890);
    assert_eq!(
        AppendStrokeUseCase.execute(KeyStroke::new(Modifiers::CONTROL, 0), &mut configuration, &target),
        EditOutcome::Applied
    );
    assert_eq!(configuration.action(KEY1, 0), Some(&keys(vec![KeyStroke::new(Modifiers::CONTROL, 0)])));
    assert_eq!(
        AppendStrokeUseCase.execute(KeyStroke::new(Modifiers::SHIFT, 0x06), &mut configuration, &target),
        EditOutcome::Applied
    );
    assert_eq!(
        configuration.action(KEY1, 0),
        Some(&keys(vec![KeyStroke::new(Modifiers::CONTROL | Modifiers::SHIFT, 0x06)]))
    );
    assert_eq!(
        AppendStrokeUseCase.execute(KeyStroke::new(Modifiers::ALT, 0), &mut configuration, &target),
        EditOutcome::ModifiersOnlyAlone
    );
}

/// A key the keyboard's vendor tool doesn't offer isn't added, pressed or set as a whole action.
#[test]
fn a_key_the_keyboard_is_not_given_stays_out() {
    let mut configuration = KeyboardConfiguration::new(3);
    let k8890 = key1(K8890);
    assert_eq!(AppendStrokeUseCase.execute(KeyStroke::key(0x68), &mut configuration, &k8890), EditOutcome::Unsupported);
    assert_eq!(
        SetActionUseCase.execute(keys(vec![KeyStroke::key(0x58)]), &mut configuration, &k8890),
        EditOutcome::Unsupported
    );
    assert!(!configuration.has_unsaved_changes());
    assert_eq!(
        AppendStrokeUseCase.execute(KeyStroke::key(0x68), &mut configuration, &key1(STANDARD)),
        EditOutcome::Applied
    );
}

#[test]
fn a_full_key_takes_no_more() {
    let mut configuration = KeyboardConfiguration::new(3);
    let target = key1(K8890);
    for _ in 0..5 {
        assert_eq!(
            AppendStrokeUseCase.execute(KeyStroke::key(0x04), &mut configuration, &target),
            EditOutcome::Applied
        );
    }
    assert_eq!(AppendStrokeUseCase.execute(KeyStroke::key(0x04), &mut configuration, &target), EditOutcome::Full(5));
}

#[test]
fn a_media_key_replaces_presses() {
    let mut configuration = KeyboardConfiguration::new(3);
    let target = key1(K8890);
    AppendStrokeUseCase.execute(KeyStroke::key(0x04), &mut configuration, &target);
    assert_eq!(
        SetActionUseCase.execute(KeyAction::Media(MediaKey::MUTE), &mut configuration, &target),
        EditOutcome::Applied
    );
    assert_eq!(configuration.action(KEY1, 0), Some(&KeyAction::Media(MediaKey::MUTE)));
    // The 8890 knows six media keys.
    assert_eq!(
        SetActionUseCase.execute(KeyAction::Media(MediaKey::CALCULATOR), &mut configuration, &target),
        EditOutcome::Unsupported
    );
    // A key pressed now starts over.
    AppendStrokeUseCase.execute(KeyStroke::key(0x05), &mut configuration, &target);
    assert_eq!(configuration.action(KEY1, 0), Some(&keys(vec![KeyStroke::key(0x05)])));
}

#[test]
fn removing_presses() {
    let mut configuration = KeyboardConfiguration::new(3);
    let target = key1(LEGACY);
    AppendStrokeUseCase.execute(KeyStroke::key(0x04), &mut configuration, &target);
    AppendStrokeUseCase.execute(KeyStroke::key(0x05), &mut configuration, &target);
    assert_eq!(RemoveLastStrokeUseCase.execute(&mut configuration, &target), EditOutcome::Applied);
    assert_eq!(configuration.action(KEY1, 0), Some(&keys(vec![KeyStroke::key(0x04)])));
    assert_eq!(RemoveLastStrokeUseCase.execute(&mut configuration, &target), EditOutcome::Applied);
    assert_eq!(configuration.action(KEY1, 0), Some(&KeyAction::Unassigned));
    assert_eq!(RemoveLastStrokeUseCase.execute(&mut configuration, &target), EditOutcome::Unsupported);
}

#[test]
fn delays() {
    let mut configuration = KeyboardConfiguration::new(3);
    let standard = key1(STANDARD);
    AppendStrokeUseCase.execute(KeyStroke::key(0x04), &mut configuration, &standard);
    AppendStrokeUseCase.execute(KeyStroke::key(0x05), &mut configuration, &standard);
    assert_eq!(SetPressDelayUseCase.execute(1, 70000, &mut configuration, &standard), EditOutcome::Applied);
    assert_eq!(
        configuration.action(KEY1, 0),
        Some(&keys(vec![KeyStroke::key(0x04), KeyStroke::key(0x05).with_delay(60000)]))
    );
    assert_eq!(SetKeyDelayUseCase.execute(100, &mut configuration, &standard), EditOutcome::Unsupported);

    let legacy = key1(LEGACY);
    assert_eq!(SetKeyDelayUseCase.execute(9000, &mut configuration, &legacy), EditOutcome::Applied);
    let Some(KeyAction::Keys(macro_)) = configuration.action(KEY1, 0) else { panic!("the key lost its presses") };
    assert_eq!(macro_.delay, 6000);
    assert_eq!(SetPressDelayUseCase.execute(0, 5, &mut configuration, &key1(K8890)), EditOutcome::Unsupported);
}

#[test]
fn clearing() {
    let mut configuration = KeyboardConfiguration::new(3);
    assert_eq!(ClearUseCase.execute(&mut configuration, &key1(STANDARD)), EditOutcome::Applied);
    assert_eq!(configuration.action(KEY1, 0), Some(&KeyAction::Unassigned));
    let layout = KeyboardLayout::named("6add1").unwrap();
    ClearUseCase.execute_all(layout, &mut configuration, 2);
    assert!(layout.controls.iter().all(|control| configuration.action(*control, 2) == Some(&KeyAction::Unassigned)));
    configuration.mark_saved();
    assert!(!configuration.has_unsaved_changes());
}

#[test]
fn lighting() {
    let mut configuration = KeyboardConfiguration::new(3);
    let k8890 = key1(K8890);
    assert_eq!(SetLightingUseCase.set_mode(2, &mut configuration, &k8890), EditOutcome::Applied);
    assert_eq!(configuration.lighting(0), Some(&LayerLighting::Mode(2)));
    assert_eq!(SetLightingUseCase.set_mode(3, &mut configuration, &k8890), EditOutcome::Unsupported);

    let legacy = target(LEGACY, Some(KEY1), 1);
    assert_eq!(SetLightingUseCase.set_color(LightColor::Red, &mut configuration, &legacy), EditOutcome::Applied);
    assert_eq!(SetLightingUseCase.set_mode(4, &mut configuration, &legacy), EditOutcome::Applied);
    assert_eq!(configuration.lighting(1), Some(&LayerLighting::ColorMode { color: LightColor::Red, mode: 4 }));

    let color = KeyColor::new(1, 2, 3);
    let standard = target(STANDARD, Some(ControlId::Key(16)), 2);
    assert_eq!(SetLightingUseCase.set_key_color(color, &mut configuration, &standard), EditOutcome::Applied);
    let Some(LayerLighting::PerKey { mode, colors }) = configuration.lighting(2) else { panic!("no colours") };
    assert_eq!(*mode, 0);
    assert_eq!(colors[15], color);
    let knob = target(STANDARD, Some(ControlId::Knob(1, KnobPart::Press)), 2);
    assert_eq!(SetLightingUseCase.set_key_color(color, &mut configuration, &knob), EditOutcome::NeedsColorKey(16));
}

#[test]
fn reading_replaces_what_the_app_had() {
    let mut configuration = KeyboardConfiguration::new(3);
    configuration.set(KeyAction::Media(MediaKey::MUTE), KEY1, 0);
    configuration.apply_read(HashMap::from([(KEY1, KeyAction::Mouse(MouseAction::LeftClick))]), 0);
    assert_eq!(configuration.action(KEY1, 0), Some(&KeyAction::Mouse(MouseAction::LeftClick)));
    assert!(!configuration.has_unsaved_changes());
}

/// A keyboard that answers as told.
#[derive(Default)]
struct FakeDevice {
    identities: RefCell<VecDeque<Result<Option<KeyboardIdentity>, KeyboardDeviceError>>>,
    /// What every layer holds, all of it read…
    actions: RefCell<LayerActions>,
    /// …but where a layer is here, what reading it gives.
    layer_reads: RefCell<HashMap<usize, Result<LayerRead, KeyboardDeviceError>>>,
    lighting: Option<LayerLighting>,
    fail_write: Cell<Option<KeyboardDeviceError>>,
    asked: Cell<usize>,
    writes: RefCell<Vec<KeyboardConfiguration>>,
    /// Actions its records can't hold.
    unstorable: RefCell<Vec<KeyAction>>,
    /// The layers asked for their actions, and for their lights, in order.
    action_reads: RefCell<Vec<usize>>,
    lighting_reads: RefCell<Vec<usize>>,
    /// The formats it answers no read in, and the formats it was asked whether it answers, in order.
    silent_formats: RefCell<Vec<RecordFormat>>,
    format_asks: RefCell<Vec<RecordFormat>>,
    /// The records that come where only part of a read is answered.
    partial_answers: RefCell<HashMap<RecordFormat, usize>>,
}

impl FakeDevice {
    fn lighting_result(&self) -> LayerLighting {
        self.lighting
            .clone()
            .unwrap_or(LayerLighting::PerKey { mode: 1, colors: KeyColor::DEFAULT_KEY_COLORS.to_vec() })
    }
}

impl KeyboardDeviceRepository for FakeDevice {
    fn ask_identity(&self) -> LocalFuture<'_, Result<Option<KeyboardIdentity>, KeyboardDeviceError>> {
        self.asked.set(self.asked.get() + 1);
        let next = self.identities.borrow_mut().pop_front().unwrap_or(Ok(None));
        Box::pin(async move { next })
    }

    fn read_actions<'a>(
        &'a self,
        layer: usize,
        _format: RecordFormat,
        _layout: &'a KeyboardLayout,
    ) -> LocalFuture<'a, Result<LayerRead, KeyboardDeviceError>> {
        self.action_reads.borrow_mut().push(layer);
        let read = self
            .layer_reads
            .borrow()
            .get(&layer)
            .cloned()
            .unwrap_or_else(|| Ok(LayerRead { actions: self.actions.borrow().clone(), unread: BTreeSet::new() }));
        Box::pin(async move { read })
    }

    fn read_answer(&self, format: RecordFormat) -> LocalFuture<'_, Result<ReadAnswer, KeyboardDeviceError>> {
        self.format_asks.borrow_mut().push(format);
        let answer = if let Some(records) = self.partial_answers.borrow().get(&format) {
            ReadAnswer { records: *records, is_whole: false }
        } else if self.silent_formats.borrow().contains(&format) {
            ReadAnswer::NOTHING
        } else {
            ReadAnswer { records: 24, is_whole: true }
        };
        Box::pin(async move { Ok(answer) })
    }

    /// As written: the fake's records hold every action as it is, but those it can't hold.
    fn stored_form(&self, action: &KeyAction, _format: RecordFormat) -> Option<KeyAction> {
        (!self.unstorable.borrow().contains(action)).then(|| action.clone())
    }

    fn read_lighting(&self, layer: usize) -> LocalFuture<'_, Result<LayerLighting, KeyboardDeviceError>> {
        self.lighting_reads.borrow_mut().push(layer);
        let lighting = self.lighting_result();
        Box::pin(async move { Ok(lighting) })
    }

    fn write<'a>(
        &'a self,
        configuration: &'a KeyboardConfiguration,
        _commands: CommandSet,
        _layout: &'a KeyboardLayout,
    ) -> LocalFuture<'a, Result<(), KeyboardDeviceError>> {
        Box::pin(async move {
            if let Some(error) = self.fail_write.get() {
                return Err(error);
            }
            self.writes.borrow_mut().push(configuration.clone());
            Ok(())
        })
    }
}

fn k884x() -> ConnectedKeyboard {
    ConnectedKeyboard {
        usb: UsbIdentity::new(0x1189, 0x8840),
        family: KeyboardFamily::K884x,
        interface_number: 0,
        channel: Channel::Hid,
        report_id: 3,
        report_length: 65,
        details: None,
    }
}

fn k8890() -> ConnectedKeyboard {
    ConnectedKeyboard {
        usb: KeyboardFamily::K8890_USB,
        family: KeyboardFamily::K8890,
        interface_number: 1,
        channel: Channel::Usb { out_endpoint: 2 },
        report_id: 3,
        report_length: 65,
        details: None,
    }
}

#[test]
fn the_8890_is_asked_nothing() {
    let device = Rc::new(FakeDevice::default());
    let identification = block_on(IdentifyKeyboardUseCase::new(device.clone()).execute(&k8890())).unwrap();
    assert_eq!(identification.commands, CommandSet::Packets { report_id: 3 });
    assert_eq!(device.asked.get(), 0);
}

#[test]
fn a_884x_keyboard_is_asked_until_it_answers() {
    let device = Rc::new(FakeDevice::default());
    let identity = KeyboardIdentity::new(6, 1, 10);
    *device.identities.borrow_mut() =
        VecDeque::from([Err(KeyboardDeviceError::InvalidReply), Ok(None), Ok(Some(identity))]);
    let identification = block_on(IdentifyKeyboardUseCase::new(device.clone()).execute(&k884x())).unwrap();
    assert_eq!(identification, KeyboardIdentification::new(STANDARD, Some(identity)));
    assert_eq!(device.asked.get(), 3);
}

#[test]
fn a_keyboard_that_never_answers_takes_fe_records() {
    let device = Rc::new(FakeDevice::default());
    let identification = block_on(IdentifyKeyboardUseCase::new(device.clone()).execute(&k884x())).unwrap();
    assert_eq!(identification, KeyboardIdentification::new(CommandSet::Records(RecordFormat::Unidentified), None));
    assert_eq!(device.asked.get(), 3);
}

#[test]
fn a_write_failure_ends_the_asking() {
    let device = Rc::new(FakeDevice::default());
    *device.identities.borrow_mut() = VecDeque::from([Err(KeyboardDeviceError::WriteFailed { code: 1 })]);
    let result = block_on(IdentifyKeyboardUseCase::new(device.clone()).execute(&k884x()));
    assert_eq!(result, Err(KeyboardDeviceError::WriteFailed { code: 1 }));
    assert_eq!(device.asked.get(), 1);
}

#[test]
fn reading_the_standard_format_reads_lights_too() {
    let device = Rc::new(FakeDevice::default());
    *device.actions.borrow_mut() = HashMap::from([(KEY1, KeyAction::Media(MediaKey::MUTE))]);
    let layout = KeyboardLayout::named("6add1").unwrap();
    let read = ReadKeyboardUseCase::new(device.clone());
    let outcome = block_on(read.execute(KeyboardConfiguration::new(3), KeyboardCapabilities::new(STANDARD), layout));
    assert_eq!(outcome.error, None);
    assert_eq!(outcome.configuration.action(KEY1, 2), Some(&KeyAction::Media(MediaKey::MUTE)));
    assert_eq!(outcome.configuration.lighting(1), Some(&device.lighting_result()));

    let legacy = block_on(read.execute(KeyboardConfiguration::new(3), KeyboardCapabilities::new(LEGACY), layout));
    assert_eq!(legacy.configuration.lighting(0), None);

    let k8890 = block_on(read.execute(KeyboardConfiguration::new(3), KeyboardCapabilities::new(K8890), layout));
    assert_eq!(k8890.error, Some(KeyboardDeviceError::Unsupported));
}

#[test]
fn saving_marks_the_changes_saved() {
    let device = Rc::new(FakeDevice::default());
    let layout = KeyboardLayout::named("6add1").unwrap();
    let capabilities = KeyboardCapabilities::new(STANDARD);
    let save = SaveKeyboardUseCase::new(device.clone());
    let mut configuration = KeyboardConfiguration::new(3);
    assert_eq!(block_on(save.execute(&configuration, capabilities, layout)), Ok(SaveOutcome::NothingToSave));
    configuration.set(KeyAction::Media(MediaKey::MUTE), KEY1, 0);
    *device.actions.borrow_mut() = HashMap::from([(KEY1, KeyAction::Media(MediaKey::MUTE))]);
    let Ok(SaveOutcome::Saved(saved, SaveCheck::Matched)) =
        block_on(save.execute(&configuration, capabilities, layout))
    else {
        panic!("not saved and matched")
    };
    assert!(!saved.has_unsaved_changes());
    assert_eq!(saved.action(KEY1, 0), Some(&KeyAction::Media(MediaKey::MUTE)));
    assert_eq!(*device.writes.borrow(), vec![configuration.clone()]);

    device.fail_write.set(Some(KeyboardDeviceError::WriteFailed { code: 7 }));
    assert_eq!(
        block_on(save.execute(&configuration, capabilities, layout)),
        Err(KeyboardDeviceError::WriteFailed { code: 7 })
    );
}

const KEY2: ControlId = ControlId::Key(2);
const KEY3: ControlId = ControlId::Key(3);

/// A layer whose answers stop part-way keeps what came, and the read goes on to the next layers; the controls that
/// didn't come are listed by layer.
#[test]
fn a_short_layer_doesnt_stop_the_read() {
    let device = Rc::new(FakeDevice::default());
    *device.actions.borrow_mut() = HashMap::from([(KEY1, KeyAction::Media(MediaKey::MUTE))]);
    let short = LayerRead {
        actions: HashMap::from([(KEY1, KeyAction::Media(MediaKey::VOLUME_UP))]),
        unread: BTreeSet::from([KEY2, KEY3]),
    };
    device.layer_reads.borrow_mut().insert(0, Ok(short));
    let layout = KeyboardLayout::named("6add1").unwrap();
    let mut configuration = KeyboardConfiguration::new(3);
    configuration.set(KeyAction::Media(MediaKey::STOP), KEY2, 0);
    let read = ReadKeyboardUseCase::new(device.clone());
    let outcome = block_on(read.execute(configuration, KeyboardCapabilities::new(LEGACY), layout));
    assert_eq!(outcome.error, None);
    assert_eq!(*device.action_reads.borrow(), vec![0, 1, 2]);
    assert_eq!(outcome.unread, BTreeMap::from([(0, BTreeSet::from([KEY2, KEY3]))]));
    assert_eq!(outcome.configuration.action(KEY1, 0), Some(&KeyAction::Media(MediaKey::VOLUME_UP)));
    assert_eq!(outcome.configuration.action(KEY1, 2), Some(&KeyAction::Media(MediaKey::MUTE)));
    // What didn't come stays as it was — changed, if it was.
    assert_eq!(outcome.configuration.action(KEY2, 0), Some(&KeyAction::Media(MediaKey::STOP)));
    assert!(outcome.configuration.is_changed(KEY2, 0));
}

/// An error still ends the read, with the layers before it applied.
#[test]
fn a_failed_layer_stops_the_read() {
    let device = Rc::new(FakeDevice::default());
    *device.actions.borrow_mut() = HashMap::from([(KEY1, KeyAction::Media(MediaKey::MUTE))]);
    device.layer_reads.borrow_mut().insert(1, Err(KeyboardDeviceError::NoReply));
    let layout = KeyboardLayout::named("6add1").unwrap();
    let read = ReadKeyboardUseCase::new(device.clone());
    let outcome = block_on(read.execute(KeyboardConfiguration::new(3), KeyboardCapabilities::new(STANDARD), layout));
    assert_eq!(outcome.error, Some(KeyboardDeviceError::NoReply));
    assert_eq!(*device.action_reads.borrow(), vec![0, 1]);
    assert!(device.lighting_reads.borrow().is_empty());
    assert_eq!(outcome.configuration.action(KEY1, 0), Some(&KeyAction::Media(MediaKey::MUTE)));
    assert_eq!(outcome.configuration.action(KEY1, 2), None);
    assert!(outcome.unread.is_empty());
}

fn saved_outcome(outcome: Result<SaveOutcome, KeyboardDeviceError>) -> (KeyboardConfiguration, SaveCheck) {
    match outcome {
        Ok(SaveOutcome::Saved(configuration, check)) => (configuration, check),
        other => panic!("not saved: {other:?}"),
    }
}

/// After the write, each layer with changed controls is read back; what reads back as written is saved.
#[test]
fn a_save_that_reads_back_as_written_matches() {
    let device = Rc::new(FakeDevice::default());
    *device.actions.borrow_mut() =
        HashMap::from([(KEY1, KeyAction::Media(MediaKey::MUTE)), (KEY2, KeyAction::Mouse(MouseAction::LeftClick))]);
    let layout = KeyboardLayout::named("6add1").unwrap();
    let mut configuration = KeyboardConfiguration::new(3);
    configuration.set(KeyAction::Media(MediaKey::MUTE), KEY1, 0);
    configuration.set(KeyAction::Mouse(MouseAction::LeftClick), KEY2, 2);
    let save = SaveKeyboardUseCase::new(device.clone());
    let (saved, check) =
        saved_outcome(block_on(save.execute(&configuration, KeyboardCapabilities::new(LEGACY), layout)));
    assert_eq!(check, SaveCheck::Matched);
    assert!(!saved.has_unsaved_changes());
    assert_eq!(*device.action_reads.borrow(), vec![0, 2]);
    // Legacy lights don't read back.
    assert!(device.lighting_reads.borrow().is_empty());
}

/// A control that reads back otherwise stays changed, with the user's action, to be saved again; the rest are saved.
#[test]
fn a_save_that_reads_back_otherwise_differs() {
    let device = Rc::new(FakeDevice::default());
    *device.actions.borrow_mut() =
        HashMap::from([(KEY1, KeyAction::Media(MediaKey::MUTE)), (KEY2, KeyAction::Unassigned)]);
    let layout = KeyboardLayout::named("6add1").unwrap();
    let mut configuration = KeyboardConfiguration::new(3);
    configuration.set(KeyAction::Media(MediaKey::MUTE), KEY1, 0);
    configuration.set(KeyAction::Media(MediaKey::STOP), KEY2, 0);
    // Neither read nor unread: outside the read, so not compared.
    configuration.set(KeyAction::Media(MediaKey::STOP), KEY3, 0);
    let save = SaveKeyboardUseCase::new(device.clone());
    let (saved, check) =
        saved_outcome(block_on(save.execute(&configuration, KeyboardCapabilities::new(STANDARD), layout)));
    assert_eq!(
        check,
        SaveCheck::Differs { controls: BTreeMap::from([(0, BTreeSet::from([KEY2]))]), lighting: BTreeSet::new() }
    );
    assert!(!saved.is_changed(KEY1, 0) && !saved.is_changed(KEY3, 0));
    assert!(saved.is_changed(KEY2, 0));
    assert_eq!(saved.action(KEY2, 0), Some(&KeyAction::Media(MediaKey::STOP)));
    assert!(saved.has_unsaved_changes());
}

/// A read-back that fails, leaves a written control unread, or meets an action the records can't hold can't tell —
/// the save still stands.
#[test]
fn a_save_that_cant_be_read_back_is_unchecked() {
    let layout = KeyboardLayout::named("6add1").unwrap();
    let mut configuration = KeyboardConfiguration::new(3);
    configuration.set(KeyAction::Media(MediaKey::MUTE), KEY1, 0);
    configuration.set(KeyAction::Media(MediaKey::MUTE), KEY1, 1);
    let capabilities = KeyboardCapabilities::new(STANDARD);

    let device = Rc::new(FakeDevice::default());
    *device.actions.borrow_mut() = HashMap::from([(KEY1, KeyAction::Media(MediaKey::MUTE))]);
    device.layer_reads.borrow_mut().insert(1, Err(KeyboardDeviceError::NoReply));
    let (saved, check) =
        saved_outcome(block_on(SaveKeyboardUseCase::new(device.clone()).execute(&configuration, capabilities, layout)));
    assert_eq!(check, SaveCheck::CouldNotCheck);
    assert!(!saved.has_unsaved_changes());
    assert_eq!(*device.action_reads.borrow(), vec![0, 1]);

    let device = Rc::new(FakeDevice::default());
    *device.actions.borrow_mut() = HashMap::from([(KEY1, KeyAction::Media(MediaKey::MUTE))]);
    let unread = LayerRead { actions: HashMap::new(), unread: BTreeSet::from([KEY1]) };
    device.layer_reads.borrow_mut().insert(0, Ok(unread));
    let (saved, check) =
        saved_outcome(block_on(SaveKeyboardUseCase::new(device).execute(&configuration, capabilities, layout)));
    assert_eq!(check, SaveCheck::CouldNotCheck);
    assert!(!saved.has_unsaved_changes());

    let device = Rc::new(FakeDevice::default());
    *device.actions.borrow_mut() = HashMap::from([(KEY1, KeyAction::Media(MediaKey::MUTE))]);
    device.unstorable.borrow_mut().push(KeyAction::Media(MediaKey::MUTE));
    let (_, check) =
        saved_outcome(block_on(SaveKeyboardUseCase::new(device).execute(&configuration, capabilities, layout)));
    assert_eq!(check, SaveCheck::CouldNotCheck);
}

/// On a keyboard that reads back, a save with nothing to compare — legacy lights alone, which don't read back —
/// matches.
#[test]
fn a_save_with_nothing_to_compare_matches() {
    let device = Rc::new(FakeDevice::default());
    let layout = KeyboardLayout::named("6add1").unwrap();
    let mut configuration = KeyboardConfiguration::new(3);
    configuration.set_lighting(LayerLighting::ColorMode { color: LightColor::Blue, mode: 3 }, 1);
    let save = SaveKeyboardUseCase::new(device.clone());
    let (saved, check) =
        saved_outcome(block_on(save.execute(&configuration, KeyboardCapabilities::new(LEGACY), layout)));
    assert_eq!(check, SaveCheck::Matched);
    assert!(!saved.has_unsaved_changes());
    assert!(device.action_reads.borrow().is_empty() && device.lighting_reads.borrow().is_empty());
}

/// Keyboards that don't read back — the 8890, and a 884x that doesn't answer — aren't asked anything after a save.
#[test]
fn keyboards_that_dont_read_back_are_not_checked() {
    let layout = KeyboardLayout::named("6add1").unwrap();
    let mut configuration = KeyboardConfiguration::new(3);
    configuration.set(KeyAction::Media(MediaKey::MUTE), KEY1, 0);
    configuration.set_lighting(LayerLighting::ColorMode { color: LightColor::Red, mode: 1 }, 0);
    for commands in [K8890, CommandSet::Records(RecordFormat::Unidentified)] {
        let device = Rc::new(FakeDevice::default());
        let save = SaveKeyboardUseCase::new(device.clone());
        let (saved, check) =
            saved_outcome(block_on(save.execute(&configuration, KeyboardCapabilities::new(commands), layout)));
        assert_eq!(check, SaveCheck::NotChecked);
        assert!(!saved.has_unsaved_changes());
        assert!(device.action_reads.borrow().is_empty() && device.lighting_reads.borrow().is_empty());
    }
}

/// On a keyboard that reads lights back, each layer whose lights changed is read back; lights that differ stay
/// changed. Layers whose lights didn't change aren't read.
#[test]
fn per_key_lights_that_read_back_otherwise_differ() {
    let device = Rc::new(FakeDevice::default());
    let layout = KeyboardLayout::named("6add1").unwrap();
    let mut configuration = KeyboardConfiguration::new(3);
    configuration.set_lighting(device.lighting_result(), 0);
    configuration.set_lighting(LayerLighting::PerKey { mode: 4, colors: KeyColor::DEFAULT_KEY_COLORS.to_vec() }, 2);
    let save = SaveKeyboardUseCase::new(device.clone());
    let (saved, check) =
        saved_outcome(block_on(save.execute(&configuration, KeyboardCapabilities::new(STANDARD), layout)));
    assert_eq!(check, SaveCheck::Differs { controls: BTreeMap::new(), lighting: BTreeSet::from([2]) });
    assert_eq!(*device.lighting_reads.borrow(), vec![0, 2]);
    assert!(device.action_reads.borrow().is_empty());
    assert!(!saved.layers()[0].lighting_changed());
    assert!(saved.layers()[2].lighting_changed());
}

// The record format

#[derive(Default)]
struct FakeOptions {
    kept: RefCell<HashMap<KeyboardModel, KeyboardOptions>>,
    known: RefCell<Vec<KeyboardModel>>,
}

impl ports::KeyboardOptionsRepository for FakeOptions {
    fn options(&self, model: &KeyboardModel) -> KeyboardOptions {
        self.kept.borrow().get(model).copied().unwrap_or_else(|| KeyboardOptions::defaults(model))
    }

    fn save(&self, options: &KeyboardOptions, model: &KeyboardModel) {
        self.kept.borrow_mut().insert(*model, *options);
    }

    fn known_models(&self) -> Vec<KeyboardModel> {
        self.known.borrow().clone()
    }

    fn remember(&self, model: &KeyboardModel) {
        if !self.known.borrow().contains(model) {
            self.known.borrow_mut().push(*model);
        }
    }
}

fn identify(
    identity: KeyboardIdentity,
    answering: &[RecordFormat],
    chosen: RecordFormatChoice,
) -> (KeyboardIdentification, Vec<RecordFormat>) {
    identify_partly(identity, answering, &[], chosen)
}

/// `partly`: the formats part of a read is answered in, and the records that come.
fn identify_partly(
    identity: KeyboardIdentity,
    answering: &[RecordFormat],
    partly: &[(RecordFormat, usize)],
    chosen: RecordFormatChoice,
) -> (KeyboardIdentification, Vec<RecordFormat>) {
    let device = Rc::new(FakeDevice::default());
    *device.partial_answers.borrow_mut() = partly.iter().copied().collect();
    *device.identities.borrow_mut() = VecDeque::from([Ok(Some(identity))]);
    *device.silent_formats.borrow_mut() = [RecordFormat::Standard, RecordFormat::Legacy]
        .into_iter()
        .filter(|format| !answering.contains(format))
        .collect();
    let options = Rc::new(FakeOptions::default());
    let model = KeyboardModel::Identified { usb: k884x().usb, identity };
    let mut kept = KeyboardOptions::defaults(&model);
    kept.record_format = chosen;
    ports::KeyboardOptionsRepository::save(options.as_ref(), &kept, &model);
    let identification =
        block_on(IdentifyKeyboardUseCase::new(device.clone()).with_options(options).execute(&k884x())).unwrap();
    let asks = device.format_asks.borrow().clone();
    (identification, asks)
}

#[test]
fn a_known_type_is_talked_to_by_its_type() {
    let (identification, asks) = identify(KeyboardIdentity::new(6, 1, 10), &[], RecordFormatChoice::Automatic);
    assert_eq!(identification.commands, STANDARD);
    assert_eq!(identification.settlement, FormatSettlement::ByType);
    assert!(asks.is_empty());
}

/// The 1189:8840 that answers 77 but reads and writes legacy records.
#[test]
fn an_untried_type_is_asked_in_the_other_format_too() {
    let (identification, asks) =
        identify(KeyboardIdentity::new(3, 1, 77), &[RecordFormat::Legacy], RecordFormatChoice::Automatic);
    assert_eq!(identification.commands, LEGACY);
    assert_eq!(identification.settlement, FormatSettlement::Answered);
    assert_eq!(asks, [RecordFormat::Standard, RecordFormat::Legacy]);
    assert!(!identification.format_may_be_wrong());
}

#[test]
fn an_untried_type_below_ten_is_asked_the_other_way() {
    let (identification, asks) =
        identify(KeyboardIdentity::new(3, 1, 5), &[RecordFormat::Standard], RecordFormatChoice::Automatic);
    assert_eq!(identification.commands, STANDARD);
    assert_eq!(asks, [RecordFormat::Legacy, RecordFormat::Standard]);
}

/// A standard firmware answers 15 of the 24 records of a legacy read: asked that first, it is asked the other way too.
#[test]
fn a_part_answer_does_not_settle_the_format() {
    let (identification, asks) = identify_partly(
        KeyboardIdentity::new(3, 1, 5),
        &[RecordFormat::Standard],
        &[(RecordFormat::Legacy, 15)],
        RecordFormatChoice::Automatic,
    );
    assert_eq!(identification.commands, STANDARD);
    assert_eq!(identification.settlement, FormatSettlement::Answered);
    assert_eq!(asks, [RecordFormat::Legacy, RecordFormat::Standard]);
}

/// Answered in full, a format is settled without asking the other.
#[test]
fn a_whole_answer_settles_the_format() {
    let both = [RecordFormat::Standard, RecordFormat::Legacy];
    let (identification, asks) = identify(KeyboardIdentity::new(3, 1, 5), &both, RecordFormatChoice::Automatic);
    assert_eq!(identification.commands, LEGACY);
    assert_eq!(asks, [RecordFormat::Legacy]);
}

/// Answered in part both ways, the longer answer is taken, and the type's format when they are as long.
#[test]
fn the_longer_of_two_part_answers_is_taken() {
    let part = |partly: &[(RecordFormat, usize)]| {
        identify_partly(KeyboardIdentity::new(3, 1, 5), &[], partly, RecordFormatChoice::Automatic)
    };
    let (longer, asks) = part(&[(RecordFormat::Legacy, 15), (RecordFormat::Standard, 18)]);
    assert_eq!(longer.commands, STANDARD);
    assert_eq!(longer.settlement, FormatSettlement::Answered);
    assert_eq!(asks, [RecordFormat::Legacy, RecordFormat::Standard]);
    assert_eq!(part(&[(RecordFormat::Legacy, 18), (RecordFormat::Standard, 18)]).0.commands, LEGACY);
    let (alone, _) = part(&[(RecordFormat::Legacy, 18)]);
    assert_eq!(alone.commands, LEGACY);
    assert_eq!(alone.settlement, FormatSettlement::Answered);
}

#[test]
fn an_untried_type_that_answers_neither_keeps_its_types_format() {
    let (identification, asks) = identify(KeyboardIdentity::new(3, 1, 77), &[], RecordFormatChoice::Automatic);
    assert_eq!(identification.commands, STANDARD);
    assert_eq!(identification.settlement, FormatSettlement::Unanswered);
    assert!(identification.format_may_be_wrong());
    assert_eq!(asks, [RecordFormat::Standard, RecordFormat::Legacy]);
}

#[test]
fn the_users_choice_is_taken() {
    let (identification, asks) =
        identify(KeyboardIdentity::new(6, 1, 10), &[RecordFormat::Standard], RecordFormatChoice::Legacy);
    assert_eq!(identification.commands, LEGACY);
    assert_eq!(identification.settlement, FormatSettlement::Chosen);
    assert!(identification.format_may_be_wrong());
    assert!(asks.is_empty());
}

#[test]
fn a_choice_given_for_the_call_comes_before_the_kept_one() {
    let device = Rc::new(FakeDevice::default());
    *device.identities.borrow_mut() = VecDeque::from([Ok(Some(KeyboardIdentity::new(6, 1, 10)))]);
    let given = FakeOptions::default();
    let model = KeyboardModel::Identified { usb: k884x().usb, identity: KeyboardIdentity::new(6, 1, 10) };
    let kept = KeyboardOptions { record_format: RecordFormatChoice::Legacy, ..KeyboardOptions::defaults(&model) };
    ports::KeyboardOptionsRepository::save(&given, &kept, &model);
    let use_case = IdentifyKeyboardUseCase::new(device).with_options(Rc::new(FakeOptions::default()));
    let identification = block_on(use_case.execute_with(&k884x(), Some(&given))).unwrap();
    assert_eq!(identification.commands, LEGACY);
    assert_eq!(identification.settlement, FormatSettlement::Chosen);
}

// Rearranging

fn rearrange(
    moves: &[(ControlId, ControlId)],
    configuration: &mut KeyboardConfiguration,
    layer: usize,
    commands: CommandSet,
) -> EditOutcome {
    let moves = moves.iter().copied().collect();
    RearrangeUseCase.execute(&moves, configuration, layer, &KeyboardCapabilities::new(commands))
}

#[test]
fn two_keys_trade_actions() {
    let (key1, key2) = (ControlId::Key(1), ControlId::Key(2));
    let mut configuration = KeyboardConfiguration::new(3);
    configuration.apply_read(
        HashMap::from([(key1, KeyAction::Media(MediaKey::MUTE)), (key2, KeyAction::Media(MediaKey::PLAY_PAUSE))]),
        1,
    );
    assert_eq!(rearrange(&[(key1, key2), (key2, key1)], &mut configuration, 1, STANDARD), EditOutcome::Applied);
    assert_eq!(configuration.action(key1, 1), Some(&KeyAction::Media(MediaKey::PLAY_PAUSE)));
    assert_eq!(configuration.action(key2, 1), Some(&KeyAction::Media(MediaKey::MUTE)));
    assert!(configuration.is_changed(key1, 1) && configuration.is_changed(key2, 1));
}

#[test]
fn what_isnt_known_moves_as_nothing() {
    let (key1, key2, key3, key4) = (ControlId::Key(1), ControlId::Key(2), ControlId::Key(3), ControlId::Key(4));
    let mut configuration = KeyboardConfiguration::new(1);
    configuration.set(KeyAction::Media(MediaKey::MUTE), key1, 0);
    rearrange(&[(key1, key2), (key2, key1)], &mut configuration, 0, STANDARD);
    assert_eq!(configuration.action(key1, 0), Some(&KeyAction::Unassigned));
    assert_eq!(configuration.action(key2, 0), Some(&KeyAction::Media(MediaKey::MUTE)));
    // Two keys the app knows nothing of stay as they are.
    rearrange(&[(key3, key4), (key4, key3)], &mut configuration, 0, STANDARD);
    assert_eq!(configuration.action(key3, 0), None);
    assert!(!configuration.is_changed(key3, 0));
}

#[test]
fn moves_must_give_every_control_one_action() {
    let mut configuration = KeyboardConfiguration::new(1);
    assert_eq!(
        rearrange(&[(ControlId::Key(1), ControlId::Key(2))], &mut configuration, 0, STANDARD),
        EditOutcome::Unsupported
    );
    // The 8890 has no knob press-and-turn.
    let knob = ControlId::Knob(1, KnobPart::PressRotateLeft);
    assert_eq!(
        rearrange(&[(ControlId::Key(1), knob), (knob, ControlId::Key(1))], &mut configuration, 0, K8890),
        EditOutcome::Unsupported
    );
}

// Options

#[test]
fn models_are_kept_by_what_the_keyboard_tells() {
    let usb = UsbIdentity::new(0x1189, 0x8840);
    let models = [
        KeyboardModel::K8890 { usb: KeyboardFamily::K8890_USB, report_id: 0 },
        KeyboardModel::Identified { usb, identity: KeyboardIdentity::new(3, 1, 77) },
        KeyboardModel::Unidentified { usb },
    ];
    let keys: Vec<String> = models.iter().map(KeyboardModel::storage_key).collect();
    assert_eq!(keys, ["1189:8890/r0", "1189:8840/3-1-77", "1189:8840"]);
    let parsed: Vec<_> = keys.iter().map(|key| KeyboardModel::from_storage_key(key)).collect();
    assert_eq!(parsed, models.map(Some));
    assert_eq!(KeyboardModel::from_storage_key("nonsense"), None);
    assert_eq!(KeyboardModel::from_storage_key("1189:8840/3-1"), None);
    assert_eq!(
        KeyboardModel::new(usb, &KeyboardIdentification::new(CommandSet::Records(RecordFormat::Unidentified), None)),
        KeyboardModel::Unidentified { usb }
    );
}

#[test]
fn models_are_listed_by_usb_id_then_report_ids_three_zero_two() {
    let usb = KeyboardFamily::K8890_USB;
    let identified =
        KeyboardModel::Identified { usb: UsbIdentity::new(0x1189, 0x8840), identity: KeyboardIdentity::new(3, 1, 77) };
    let mut models = vec![
        KeyboardModel::K8890 { usb, report_id: 2 },
        KeyboardModel::K8890 { usb, report_id: 0 },
        KeyboardModel::K8890 { usb, report_id: 3 },
        identified,
    ];
    models.sort();
    assert_eq!(
        models,
        [
            identified,
            KeyboardModel::K8890 { usb, report_id: 3 },
            KeyboardModel::K8890 { usb, report_id: 0 },
            KeyboardModel::K8890 { usb, report_id: 2 },
        ]
    );
}

#[test]
fn the_8890_starts_with_what_was_seen_to_work() {
    let usb = KeyboardFamily::K8890_USB;
    let defaults = |report_id| KeyboardOptions::defaults(&KeyboardModel::K8890 { usb, report_id });
    assert!(defaults(3).is_on(K8890Extension::FunctionKeys));
    assert!(!defaults(0).is_on(K8890Extension::FunctionKeys));
    assert!(defaults(3).is_on(K8890Extension::MediaKeys));
    assert!(!defaults(2).is_on(K8890Extension::MediaKeys));
    assert!(defaults(2).prevents_lighting_key_repeat);
}

#[test]
fn the_8890s_extensions_open_keys() {
    let plain = KeyboardCapabilities::new(K8890);
    assert!(!plain.takes(0x68));
    assert_eq!(plain.media_keys(), &MediaKey::BASIC);
    let all = K8890Extensions { function_keys: true, media_keys: true };
    let opened = KeyboardCapabilities::with_extensions(K8890, all);
    assert!(opened.takes(0x68) && opened.takes(0x73) && !opened.takes(0x74));
    assert_eq!(opened.media_keys(), &MediaKey::ALL);
    // Report ID 0 has codes for six media keys only; a 884x keyboard takes no extension.
    let zero = KeyboardCapabilities::with_extensions(CommandSet::Packets { report_id: 0 }, all);
    assert!(zero.takes(0x68));
    assert_eq!(zero.media_keys(), &MediaKey::BASIC);
    assert_eq!(KeyboardCapabilities::with_extensions(LEGACY, all).extensions, K8890Extensions::NONE);
}

#[test]
fn only_keyboards_with_options_are_remembered_and_listed_in_order() {
    let repository = Rc::new(FakeOptions::default());
    let use_case = KeyboardOptionsUseCase::new(repository.clone());
    let usb = UsbIdentity::new(0x1189, 0x8840);
    use_case.remember(&KeyboardModel::Unidentified { usb });
    use_case.remember(&KeyboardModel::K8890 { usb: KeyboardFamily::K8890_USB, report_id: 0 });
    use_case.remember(&KeyboardModel::Identified { usb, identity: KeyboardIdentity::new(3, 1, 77) });
    assert_eq!(repository.known.borrow().len(), 2);
    assert_eq!(
        use_case.known_models(),
        [
            KeyboardModel::Identified { usb, identity: KeyboardIdentity::new(3, 1, 77) },
            KeyboardModel::K8890 { usb: KeyboardFamily::K8890_USB, report_id: 0 },
        ]
    );
}
