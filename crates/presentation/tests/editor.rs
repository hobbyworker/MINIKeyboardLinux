use std::cell::{Cell, RefCell};
use std::collections::{BTreeSet, HashMap};
use std::rc::Rc;

use futures::executor::{LocalPool, LocalSpawner, block_on};
use futures::task::LocalSpawnExt;

use domain::ports::{
    KeyboardConnectionRepository, KeyboardDeviceRepository, KeyboardOptionsRepository, KeyboardSourceRepository,
    LayerActions, LayerRead, LayoutProfileRepository, LocalFuture, ReadAnswer, Updates,
};
use domain::usecases::*;
use domain::{
    AttachedKeyboard, AttachedKeyboards, Channel, CommandSet, ConnectedKeyboard, ConnectionState, ControlId, KeyAction,
    KeyColor, KeyboardConfiguration, KeyboardDeviceError, KeyboardFamily, KeyboardIdentity, KeyboardLayout,
    KeyboardModel, KeyboardOptions, KeyboardSource, KnobPart, LayerLighting, LayoutProfile, MediaKey, RecordFormat,
    RecordFormatChoice, SimulatedModel, UsbIdentity,
};
use presentation::*;

/// A keyboard that is plugged in when told — and the keyboards plugged in, and the ones chosen.
struct FakeConnection {
    sender: async_channel::Sender<ConnectionState>,
    receiver: RefCell<Option<async_channel::Receiver<ConnectionState>>>,
    attached_sender: async_channel::Sender<AttachedKeyboards>,
    attached_receiver: RefCell<Option<async_channel::Receiver<AttachedKeyboards>>>,
    selected: RefCell<Vec<String>>,
}

struct Receiving<T>(async_channel::Receiver<T>);

impl<T> Updates<T> for Receiving<T> {
    fn next(&mut self) -> LocalFuture<'_, Option<T>> {
        Box::pin(async move { self.0.recv().await.ok() })
    }
}

impl FakeConnection {
    fn new() -> Self {
        let (sender, receiver) = async_channel::unbounded();
        sender.try_send(ConnectionState::Searching).unwrap();
        let (attached_sender, attached_receiver) = async_channel::unbounded();
        Self {
            sender,
            receiver: RefCell::new(Some(receiver)),
            attached_sender,
            attached_receiver: RefCell::new(Some(attached_receiver)),
            selected: RefCell::default(),
        }
    }
}

impl KeyboardConnectionRepository for FakeConnection {
    fn connection_states(&self) -> Box<dyn Updates<ConnectionState>> {
        Box::new(Receiving(self.receiver.borrow_mut().take().expect("one subscriber")))
    }

    fn retry(&self) {}

    fn attached_keyboards(&self) -> Box<dyn Updates<AttachedKeyboards>> {
        Box::new(Receiving(self.attached_receiver.borrow_mut().take().expect("one subscriber")))
    }

    fn select_keyboard(&self, id: &str) {
        self.selected.borrow_mut().push(id.to_owned());
    }
}

/// A keyboard that answers as it is told to, when its gates let it.
#[derive(Default)]
struct FakeDevice {
    identity: Cell<Option<KeyboardIdentity>>,
    fail_identity: Cell<Option<KeyboardDeviceError>>,
    actions: RefCell<LayerActions>,
    /// Controls whose answers don't come, on every layer.
    unread: RefCell<BTreeSet<ControlId>>,
    fail_reads: Cell<Option<KeyboardDeviceError>>,
    fail_write: Cell<Option<KeyboardDeviceError>>,
    writes: RefCell<Vec<KeyboardConfiguration>>,
    reads: Cell<usize>,
    /// Holds the answer to "who are you".
    identity_gate: Gate,
    /// Holds reads and writes.
    transfer_gate: Gate,
    /// The formats it answers no read in.
    silent_formats: RefCell<Vec<RecordFormat>>,
    /// The formats it was read in, in order.
    read_formats: RefCell<Vec<RecordFormat>>,
}

#[derive(Default)]
struct Gate(RefCell<Option<async_channel::Receiver<()>>>);

impl Gate {
    /// Holds what passes from now until the sender returned is dropped.
    fn hold(&self) -> async_channel::Sender<()> {
        let (sender, receiver) = async_channel::bounded(1);
        *self.0.borrow_mut() = Some(receiver);
        sender
    }

    /// Waits while the gate holds.
    async fn pass(&self) {
        let held = self.0.borrow().clone();
        if let Some(held) = held {
            let _ = held.recv().await;
        }
    }
}

impl KeyboardDeviceRepository for FakeDevice {
    /// The answer when asked, given when the gate lets it.
    fn ask_identity(&self) -> LocalFuture<'_, Result<Option<KeyboardIdentity>, KeyboardDeviceError>> {
        let answer = match self.fail_identity.get() {
            Some(error) => Err(error),
            None => Ok(self.identity.get()),
        };
        Box::pin(async move {
            self.identity_gate.pass().await;
            answer
        })
    }

    /// The actions the keyboard holds when the gate lets the read through.
    fn read_actions<'a>(
        &'a self,
        _: usize,
        format: RecordFormat,
        _: &'a KeyboardLayout,
    ) -> LocalFuture<'a, Result<LayerRead, KeyboardDeviceError>> {
        self.reads.set(self.reads.get() + 1);
        self.read_formats.borrow_mut().push(format);
        Box::pin(async move {
            self.transfer_gate.pass().await;
            if let Some(error) = self.fail_reads.get() {
                return Err(error);
            }
            let unread = self.unread.borrow().clone();
            let mut actions = self.actions.borrow().clone();
            actions.retain(|control, _| !unread.contains(control));
            Ok(LayerRead { actions, unread })
        })
    }

    fn read_answer(&self, format: RecordFormat) -> LocalFuture<'_, Result<ReadAnswer, KeyboardDeviceError>> {
        let silent = self.silent_formats.borrow().contains(&format);
        let answer = if silent { ReadAnswer::NOTHING } else { ReadAnswer { records: 24, is_whole: true } };
        Box::pin(async move { Ok(answer) })
    }

    fn stored_form(&self, action: &KeyAction, _: RecordFormat) -> Option<KeyAction> {
        Some(action.clone())
    }

    fn read_lighting(&self, _: usize) -> LocalFuture<'_, Result<LayerLighting, KeyboardDeviceError>> {
        Box::pin(async { Ok(LayerLighting::PerKey { mode: 0, colors: KeyColor::DEFAULT_KEY_COLORS.to_vec() }) })
    }

    fn write<'a>(
        &'a self,
        configuration: &'a KeyboardConfiguration,
        _: CommandSet,
        _: &'a KeyboardLayout,
    ) -> LocalFuture<'a, Result<(), KeyboardDeviceError>> {
        Box::pin(async move {
            self.transfer_gate.pass().await;
            if let Some(error) = self.fail_write.get() {
                return Err(error);
            }
            self.writes.borrow_mut().push(configuration.clone());
            Ok(())
        })
    }
}

#[derive(Default)]
struct Profiles(RefCell<HashMap<UsbIdentity, LayoutProfile>>);

impl LayoutProfileRepository for Profiles {
    fn profile(&self, keyboard: UsbIdentity) -> Option<LayoutProfile> {
        self.0.borrow().get(&keyboard).cloned()
    }

    fn save(&self, profile: LayoutProfile, keyboard: UsbIdentity) {
        self.0.borrow_mut().insert(keyboard, profile);
    }
}

/// Each keyboard's options, as kept.
#[derive(Default)]
struct Options {
    kept: RefCell<HashMap<KeyboardModel, KeyboardOptions>>,
    known: RefCell<Vec<KeyboardModel>>,
}

impl KeyboardOptionsRepository for Options {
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

/// The simulator's switch, and the keyboards chosen through it.
#[derive(Default)]
struct FakeSource(RefCell<Vec<KeyboardSource>>);

impl KeyboardSourceRepository for FakeSource {
    fn current(&self) -> KeyboardSource {
        self.0.borrow().last().cloned().unwrap_or(KeyboardSource::Hardware)
    }

    fn select(&self, source: KeyboardSource) {
        self.0.borrow_mut().push(source);
    }
}

struct Fixture {
    connection: Rc<FakeConnection>,
    device: Rc<FakeDevice>,
    profiles: Rc<Profiles>,
    source: Rc<FakeSource>,
    options: Rc<Options>,
    editor: Rc<EditorModel>,
    pool: LocalPool,
    spawner: LocalSpawner,
}

impl Fixture {
    fn new() -> Self {
        Self::with(FakeDevice::default(), Options::default(), FakeSource::default())
    }

    fn with(device: FakeDevice, options: Options, source: FakeSource) -> Self {
        let connection = Rc::new(FakeConnection::new());
        let device = Rc::new(device);
        let profiles = Rc::new(Profiles::default());
        let source = Rc::new(source);
        let options = Rc::new(options);
        let editor = EditorModel::new(EditorDependencies {
            observe_connection: ObserveConnectionUseCase::new(connection.clone()),
            retry_connection: RetryConnectionUseCase::new(connection.clone()),
            identify_keyboard: IdentifyKeyboardUseCase::with_attempts(device.clone(), 1).with_options(options.clone()),
            resolve_layout: ResolveLayoutUseCase::new(profiles.clone()),
            choose_layout: ChooseLayoutUseCase::new(profiles.clone()),
            read_keyboard: ReadKeyboardUseCase::new(device.clone()),
            save_keyboard: SaveKeyboardUseCase::new(device.clone()),
            keyboard_source: Some(KeyboardSourceUseCase::new(source.clone())),
            attached_keyboards: Some((
                ObserveAttachedKeyboardsUseCase::new(connection.clone()),
                SelectKeyboardUseCase::new(connection.clone()),
            )),
            keyboard_options: Some(KeyboardOptionsUseCase::new(options.clone())),
        });
        let pool = LocalPool::new();
        let spawner = pool.spawner();
        spawner.spawn_local(editor.run()).unwrap();
        let mut fixture = Self { connection, device, profiles, source, options, editor, pool, spawner };
        fixture.settle();
        fixture
    }

    fn plug(&mut self, keyboard: ConnectedKeyboard) {
        self.connection.sender.try_send(ConnectionState::Connected(keyboard)).unwrap();
        self.settle();
    }

    /// The keyboard goes, and with `next` another comes in its place.
    fn replug(&mut self, next: Option<ConnectedKeyboard>) {
        self.connection.sender.try_send(ConnectionState::Searching).unwrap();
        if let Some(next) = next {
            self.connection.sender.try_send(ConnectionState::Connected(next)).unwrap();
        }
        self.settle();
    }

    fn settle(&mut self) {
        self.pool.run_until_stalled();
    }

    fn run<F: Future<Output = ()> + 'static>(&mut self, work: F) {
        self.spawner.spawn_local(work).unwrap();
        self.settle();
    }

    fn save(&mut self) {
        let editor = self.editor.clone();
        self.run(async move { editor.save().await });
    }

    fn read(&mut self) {
        let editor = self.editor.clone();
        self.run(async move { editor.read().await });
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

fn k8840() -> ConnectedKeyboard {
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

fn key(usage: u8) -> &'static KeyUsage {
    KeyUsage::named(usage).unwrap()
}

const A: u8 = 0x04;
const C: u8 = 0x06;

fn control(drawing: &KeyboardDrawing, control: ControlRef) -> &ControlDrawing {
    drawing.controls.iter().find(|drawn| drawn.control == control).unwrap()
}

fn caption(editor: &EditorModel, key: u8) -> ActionCaption {
    control(&editor.drawing().unwrap(), ControlRef::key(key)).caption.clone()
}

#[test]
fn the_8890_is_arranged() {
    let mut fixture = Fixture::new();
    fixture.plug(k8890());
    let editor = &fixture.editor;
    assert!(editor.is_ready());
    assert_eq!(
        editor.status(),
        ConnectionStatus::Connected {
            usb: "1189:8890".into(),
            keys: None,
            knobs: None,
            is_identified: true,
            is_simulated: false
        }
    );
    assert!(editor.is_choosing_layout());
    assert!(!editor.reads_back());
    assert_eq!(editor.available_tabs(), vec![EditorTab::Keys, EditorTab::Media, EditorTab::Mouse, EditorTab::Lighting]);
    assert_eq!(fixture.device.reads.get(), 0);
    let sheet = editor.layout_sheet().unwrap();
    assert_eq!(sheet.mode, LayoutSheetMode::Arrangement { keys: 12, columns: 4, knobs: 2, max_keys: 12, max_knobs: 2 });
    assert!(sheet.is_required);

    editor.choose_arrangement(6, 3, 1, 0);
    assert!(!editor.is_choosing_layout());
    assert_eq!(fixture.profiles.0.borrow()[&KeyboardFamily::K8890_USB].layout_id, "grid-6-3-1");
    assert_eq!(editor.drawing().unwrap().controls.len(), 9);

    editor.select(ControlRef::key(1));
    editor.toggle(ModifierKey::Super);
    assert_eq!(editor.held_modifier_text().as_deref(), Some("Super"));
    editor.press(key(C));
    assert!(editor.held_modifiers().is_empty());
    assert_eq!(
        editor.selection_state().unwrap().binding,
        BindingState::Presses { strokes: vec!["Super+C".into()], key_delay: 0, used: 1, limit: 5 }
    );
    let drawing = editor.drawing().unwrap();
    assert!(control(&drawing, ControlRef::key(1)).is_changed);
    assert_eq!(control(&drawing, ControlRef::key(1)).caption, ActionCaption::Presses("Super+C".into()));
    assert!(editor.has_unsaved_changes());

    fixture.save();
    let editor = &fixture.editor;
    assert_eq!(editor.notice(), Some(Notice::Saved { simulated: false }));
    assert!(!editor.has_unsaved_changes());
    assert_eq!(fixture.device.writes.borrow().len(), 1);

    // The Windows tool's keys, in its arrangement — no non-US keys or Keypad Enter — and F13–F24, which report ID 3 was
    // seen to take.
    assert_eq!(editor.vendor_key_arrangement(), KeyArrangement::Alphabetical);
    assert_eq!(editor.more_keys().len(), 12);
    let off: Vec<BoardFace> =
        editor.key_board().into_iter().filter(|cap| !cap.is_enabled).map(|cap| cap.face).collect();
    assert_eq!(off, vec![BoardFace::Key(*key(0x58))]);
    let groups = editor.key_groups();
    assert_eq!(groups.iter().find(|group| group.kind == KeyGroupKind::FunctionKeys).unwrap().keys.len(), 24);
    assert_eq!(groups.iter().map(|group| group.keys.len()).sum::<usize>(), 107);
    editor.press(key(0x58));
    assert_eq!(editor.notice(), Some(Notice::Unsupported));
    assert!(!editor.has_unsaved_changes());
}

#[test]
fn a_standard_keyboard_is_read_on_connect() {
    let mut fixture = Fixture::new();
    fixture.device.identity.set(Some(KeyboardIdentity::new(6, 1, 10)));
    *fixture.device.actions.borrow_mut() = [(domain::ControlId::Key(2), KeyAction::Media(MediaKey::MUTE))].into();
    fixture.plug(k8840());
    let editor = &fixture.editor;
    assert!(editor.is_ready() && fixture.device.reads.get() > 0);
    assert_eq!(
        editor.status(),
        ConnectionStatus::Connected {
            usb: "1189:8840".into(),
            keys: Some(6),
            knobs: Some(1),
            is_identified: true,
            is_simulated: false
        }
    );
    assert!(!editor.is_choosing_layout());
    assert_eq!(editor.layout_sheet().unwrap().mode, LayoutSheetMode::Fixed);
    assert_eq!(
        control(&editor.drawing().unwrap(), ControlRef::key(2)).caption,
        ActionCaption::Media(MediaChoice::Mute)
    );
    assert_eq!(editor.available_tabs(), EditorTab::ALL.to_vec());
    assert_eq!(editor.notice(), None);
    assert_eq!(editor.vendor_key_arrangement(), KeyArrangement::Qwerty);
    assert!(editor.key_board().iter().all(|cap| cap.is_enabled));
    assert_eq!(editor.more_keys().len(), 14);

    editor.set_tab(EditorTab::Lighting);
    editor.select(ControlRef::key(1));
    let first = KeyColor::DEFAULT_KEY_COLORS[0];
    assert_eq!(
        control(&editor.drawing().unwrap(), ControlRef::key(1)).led_color,
        Some(Rgb::new(first.red, first.green, first.blue))
    );
    let Some(LightingPage::PerKeyColor { modes, keys, selected, .. }) = editor.lighting_page() else {
        panic!("not the per-key page")
    };
    assert!(modes == (0..=5).collect::<Vec<_>>() && keys == 16);
    assert_eq!(selected.unwrap().title, ControlTitle::Key(1));
    editor.set_key_color(Rgb::new(1, 2, 3));
    editor.set_lighting_mode(4);
    let Some(LightingPage::PerKeyColor { active_mode, selected, .. }) = editor.lighting_page() else { panic!() };
    assert!(active_mode == Some(4) && selected.unwrap().color == Rgb::new(1, 2, 3));

    editor.set_tab(EditorTab::Delay);
    editor.press(key(A));
    editor.press(key(C));
    editor.set_delay(1, 250);
    assert_eq!(
        editor.delay_page(),
        DelayPage::PerPress {
            range: 0..=60000,
            presses: vec![
                PressDelay { index: 0, text: "A".into(), delay: 0 },
                PressDelay { index: 1, text: "C".into(), delay: 250 },
            ],
        }
    );
}

#[test]
fn edits_need_a_selection_and_room() {
    let mut fixture = Fixture::new();
    fixture.plug(k8890());
    let editor = &fixture.editor;
    editor.press(key(A));
    assert_eq!(editor.notice(), Some(Notice::SelectControlFirst));
    editor.select(ControlRef::key(1));
    for _ in 0..6 {
        editor.press(key(A));
    }
    assert_eq!(editor.notice(), Some(Notice::Full(5)));
    assert_eq!(editor.media_choices().len(), 21);
    let id = editor.keyboard_settings()[0].id.clone();
    editor.set_extension(KeyExtension::MediaKeys, false, &id);
    assert_eq!(
        editor.media_choices(),
        vec![
            MediaChoice::PlayPause,
            MediaChoice::PreviousTrack,
            MediaChoice::NextTrack,
            MediaChoice::Mute,
            MediaChoice::VolumeUp,
            MediaChoice::VolumeDown
        ]
    );
    editor.assign_media(MediaChoice::Calculator);
    assert_eq!(editor.notice(), Some(Notice::Unsupported));
    editor.assign_media(MediaChoice::Mute);
    assert_eq!(editor.selected_caption(), Some(ActionCaption::Media(MediaChoice::Mute)));
    editor.toggle(ModifierKey::Shift);
    editor.assign_held_modifiers();
    assert_eq!(
        editor.selection_state().unwrap().binding,
        BindingState::Presses { strokes: vec!["Shift".into()], key_delay: 0, used: 1, limit: 5 }
    );
    editor.press(key(A));
    assert_eq!(
        editor.selection_state().unwrap().binding,
        BindingState::Presses { strokes: vec!["Shift+A".into()], key_delay: 0, used: 1, limit: 5 }
    );
    editor.clear_selected();
    assert_eq!(editor.selection_state().unwrap().binding, BindingState::Nothing);
    editor.select(ControlRef::key(2));
    assert_eq!(editor.selection_state().unwrap().binding, BindingState::Unknown);
    editor.set_lighting_mode(2);
    assert_eq!(editor.lighting_page(), Some(LightingPage::Modes { modes: vec![0, 1, 2], active: Some(2) }));
}

#[test]
fn a_failed_save_keeps_the_changes() {
    let mut fixture = Fixture::new();
    fixture.device.fail_write.set(Some(KeyboardDeviceError::WriteFailed { code: -7 }));
    fixture.plug(k8890());
    fixture.save();
    assert_eq!(fixture.editor.notice(), Some(Notice::NothingToSave));
    fixture.editor.set_lighting_mode(1);
    fixture.save();
    assert_eq!(fixture.editor.notice(), Some(Notice::WriteFailed(-7)));
    assert!(fixture.editor.has_unsaved_changes());
}

#[test]
fn unplugging_forgets_the_keyboard() {
    let mut fixture = Fixture::new();
    fixture.plug(k8890());
    fixture.editor.select(ControlRef::key(2));
    fixture.connection.sender.try_send(ConnectionState::Searching).unwrap();
    fixture.settle();
    let editor = &fixture.editor;
    assert_eq!(editor.status(), ConnectionStatus::Searching);
    assert_eq!(editor.selected_control(), None);
    assert!(!editor.is_ready());
    assert_eq!(editor.keyboard_info(), None);
}

/// Unplugged, the last keyboard is still drawn, but its shape can't be changed — and its sheet goes with it.
#[test]
fn unplugged_the_shape_cant_change() {
    let mut fixture = Fixture::new();
    fixture.plug(k8890());
    assert!(fixture.editor.has_layout());
    assert!(fixture.editor.is_choosing_layout());
    fixture.connection.sender.try_send(ConnectionState::Searching).unwrap();
    fixture.settle();
    let editor = &fixture.editor;
    assert!(editor.drawing().is_some());
    assert!(!editor.has_layout());
    assert!(!editor.is_choosing_layout());
    assert_eq!(editor.layout_sheet(), None);
    editor.set_choosing_layout(true);
    assert!(!editor.is_choosing_layout());
}

/// With several keyboards plugged in, each is a choice — those with the same USB ID numbered — and choosing one asks
/// the connection to open it. One keyboard alone is no choice.
#[test]
fn several_keyboards_are_choices() {
    let mut fixture = Fixture::new();
    let attached = |id: &str, usb: UsbIdentity, location: &str| AttachedKeyboard {
        id: id.to_owned(),
        usb,
        location: location.to_owned(),
    };
    let first = attached("a", k8890().usb, "1-1");
    let second = attached("b", k8890().usb, "1-2");
    let third = attached("c", k8840().usb, "1-3");
    let send = |keyboards: Vec<AttachedKeyboard>, selected: &str| AttachedKeyboards {
        keyboards,
        selected: Some(selected.to_owned()),
    };
    fixture.connection.attached_sender.try_send(send(vec![first.clone()], "a")).unwrap();
    fixture.settle();
    assert!(fixture.editor.keyboard_choices().is_empty());
    fixture.connection.attached_sender.try_send(send(vec![first, second, third], "b")).unwrap();
    fixture.settle();
    let choice = |id: &str, title: &str, is_selected: bool| KeyboardChoice {
        id: id.to_owned(),
        title: title.to_owned(),
        is_selected,
    };
    assert_eq!(
        fixture.editor.keyboard_choices(),
        vec![choice("a", "1189:8890 (1)", false), choice("b", "1189:8890 (2)", true), choice("c", "1189:8840", false)]
    );
    fixture.editor.select_keyboard("c");
    assert_eq!(*fixture.connection.selected.borrow(), vec!["c".to_owned()]);
}

/// A 884x keyboard that doesn't answer picks one of the app's layouts; rotating turns the drawing.
#[test]
fn the_layout_sheet() {
    let mut fixture = Fixture::new();
    fixture.plug(k8840());
    let editor = &fixture.editor;
    let Some(LayoutSheetMode::Catalog { choices, selected_id }) = editor.layout_sheet().map(|sheet| sheet.mode) else {
        panic!("no catalog")
    };
    assert!(choices.len() == 26 && selected_id == "15add3");
    editor.choose_layout(Some("9add2"), 1);
    assert_eq!(editor.layout_sheet().unwrap().quarter_turns, 1);
    let upright = editor.preview_drawing(Some("9add2"), 0).unwrap();
    let turned = editor.preview_drawing(Some("9add2"), 1).unwrap();
    assert!((upright.bounds.width - turned.bounds.height).abs() < 0.001);
    assert!(editor.preview_arrangement(0, 1, 0, 0).is_none());
    editor.rotate();
    assert_eq!(editor.layout_sheet().unwrap().quarter_turns, 2);
}

#[test]
fn listeners_hear_every_change() {
    let mut fixture = Fixture::new();
    let heard = Rc::new(Cell::new(0));
    let counter = heard.clone();
    fixture.editor.subscribe(move || counter.set(counter.get() + 1));
    fixture.plug(k8890());
    assert!(heard.get() > 0);
    let before = heard.get();
    fixture.editor.set_tab(EditorTab::Media);
    assert_eq!(heard.get(), before + 1);
}

#[test]
fn a_notice_goes_only_when_it_is_still_shown() {
    let mut fixture = Fixture::new();
    fixture.plug(k8890());
    let editor = &fixture.editor;
    editor.set_extension(KeyExtension::MediaKeys, false, &editor.keyboard_settings()[0].id);
    editor.press(key(A));
    let first = editor.notice_serial();
    editor.select(ControlRef::knob(1, KnobAction::Press));
    editor.assign_media(MediaChoice::Calculator);
    assert_eq!(editor.notice(), Some(Notice::Unsupported));
    editor.expire_notice(first);
    assert_eq!(editor.notice(), Some(Notice::Unsupported));
    editor.expire_notice(editor.notice_serial());
    assert_eq!(editor.notice(), None);
    let _ = KnobPart::Press;
}

/// A read the keyboard changes under is dropped — what came after the change came from the next keyboard — and a
/// keyboard that came meanwhile, passed over while the read was under way, is identified once it ends.
#[test]
fn a_read_across_a_keyboard_change_is_dropped() {
    let mut fixture = Fixture::new();
    let holding = |key: u8, media: MediaKey| [(domain::ControlId::Key(key), KeyAction::Media(media))].into();
    fixture.device.identity.set(Some(KeyboardIdentity::new(6, 1, 10)));
    *fixture.device.actions.borrow_mut() = holding(2, MediaKey::MUTE);
    fixture.plug(k8840());

    // Unplugged during a read: what was there before stays.
    let transfers = fixture.device.transfer_gate.hold();
    fixture.read();
    assert_eq!(fixture.editor.activity(), Some(Activity::Reading));
    *fixture.device.actions.borrow_mut() = holding(3, MediaKey::PLAY_PAUSE);
    fixture.replug(None);
    drop(transfers);
    fixture.settle();
    let editor = &fixture.editor;
    assert_eq!(editor.activity(), None);
    assert_eq!(editor.notice(), Some(Notice::KeyboardGone));
    assert_eq!(caption(editor, 2), ActionCaption::Media(MediaChoice::Mute));
    assert_ne!(caption(editor, 3), ActionCaption::Media(MediaChoice::PlayPause));
    editor.dismiss_notice();

    // Plugged in again, then swapped for another of its USB ID during a read.
    fixture.plug(k8840());
    assert_eq!(caption(&fixture.editor, 3), ActionCaption::Media(MediaChoice::PlayPause));
    let transfers = fixture.device.transfer_gate.hold();
    fixture.read();
    let identity = fixture.device.identity_gate.hold();
    *fixture.device.actions.borrow_mut() = holding(4, MediaKey::VOLUME_UP);
    fixture.replug(Some(k8840()));
    assert!(matches!(fixture.editor.status(), ConnectionStatus::Connected { is_identified: false, .. }));
    assert_eq!(fixture.editor.activity(), Some(Activity::Reading));
    drop(transfers);
    fixture.settle();
    assert_eq!(fixture.editor.notice(), Some(Notice::KeyboardGone));
    assert_eq!(fixture.editor.activity(), Some(Activity::Identifying));
    drop(identity);
    fixture.settle();
    let editor = &fixture.editor;
    assert!(editor.is_ready());
    assert_eq!(caption(editor, 4), ActionCaption::Media(MediaChoice::VolumeUp));
}

/// An identification the keyboard changes under is dropped, even when the next keyboard looks the same — two of one
/// USB ID do — and the next one is asked in its turn.
#[test]
fn an_identification_across_a_keyboard_change_is_dropped() {
    let mut fixture = Fixture::new();
    fixture.device.fail_identity.set(Some(KeyboardDeviceError::NoReply));
    fixture.plug(k8840());
    assert_eq!(fixture.editor.notice(), Some(Notice::IdentifyFailed));

    // Asked again, it is swapped for another of its USB ID before it answers.
    fixture.device.fail_identity.set(None);
    fixture.device.identity.set(Some(KeyboardIdentity::new(6, 1, 10)));
    let identity = fixture.device.identity_gate.hold();
    let editor = fixture.editor.clone();
    fixture.run(async move { editor.identify().await });
    assert_eq!(fixture.editor.activity(), Some(Activity::Identifying));
    fixture.device.identity.set(Some(KeyboardIdentity::new(9, 2, 10)));
    fixture.replug(Some(k8840()));
    drop(identity);
    fixture.settle();
    let editor = &fixture.editor;
    assert_eq!(editor.notice(), Some(Notice::KeyboardGone));
    assert!(editor.is_ready());
    assert_eq!(
        editor.status(),
        ConnectionStatus::Connected {
            usb: "1189:8840".into(),
            keys: Some(9),
            knobs: Some(2),
            is_identified: true,
            is_simulated: false
        }
    );
}

/// A save the keyboard goes during says so, and leaves the changes to save.
#[test]
fn a_save_across_a_keyboard_change_is_not_saved() {
    let mut fixture = Fixture::new();
    fixture.plug(k8890());
    fixture.editor.set_lighting_mode(1);
    let transfers = fixture.device.transfer_gate.hold();
    fixture.save();
    assert_eq!(fixture.editor.activity(), Some(Activity::Saving));
    fixture.replug(None);
    drop(transfers);
    fixture.settle();
    let editor = &fixture.editor;
    assert_eq!(editor.activity(), None);
    assert_eq!(editor.notice(), Some(Notice::KeyboardGone));
    assert!(editor.has_unsaved_changes());
}

/// While the keyboard is being read, no other is opened and the simulator stays as it is.
#[test]
fn no_switching_while_busy() {
    let mut fixture = Fixture::new();
    fixture.device.identity.set(Some(KeyboardIdentity::new(6, 1, 10)));
    fixture.plug(k8840());
    assert!(fixture.editor.can_switch_keyboard());
    let transfers = fixture.device.transfer_gate.hold();
    fixture.read();
    let editor = &fixture.editor;
    assert!(!editor.can_switch_keyboard());
    let simulated = editor.simulator_choices()[0].id.clone();
    editor.select_keyboard("b");
    editor.select_simulator(Some(&simulated));
    assert!(fixture.connection.selected.borrow().is_empty());
    assert!(fixture.source.0.borrow().is_empty());
    assert_eq!(editor.active_simulator_id(), None);
    assert_eq!(editor.pending_switch(), None);

    drop(transfers);
    fixture.settle();
    let editor = &fixture.editor;
    assert!(editor.can_switch_keyboard());
    editor.select_keyboard("b");
    assert_eq!(*fixture.connection.selected.borrow(), vec!["b".to_owned()]);
    editor.select_simulator(Some(&simulated));
    assert_eq!(editor.active_simulator_id(), Some(simulated));
}

/// With changes not saved, a switch waits for the user to agree to lose them; without, nothing is asked.
#[test]
fn switching_with_unsaved_changes_asks_first() {
    let mut fixture = Fixture::new();
    fixture.plug(k8890());
    let editor = &fixture.editor;
    editor.select_keyboard("b");
    assert_eq!(editor.pending_switch(), None);
    assert_eq!(*fixture.connection.selected.borrow(), vec!["b".to_owned()]);

    editor.set_lighting_mode(1);
    editor.select_keyboard("c");
    assert_eq!(editor.pending_switch(), Some(PendingSwitch::Keyboard("c".into())));
    editor.cancel_switch();
    assert_eq!(editor.pending_switch(), None);
    assert!(editor.is_ready() && editor.has_unsaved_changes());
    assert_eq!(*fixture.connection.selected.borrow(), vec!["b".to_owned()]);
    editor.select_keyboard("c");
    block_on(editor.confirm_switch());
    assert_eq!(editor.pending_switch(), None);
    assert_eq!(*fixture.connection.selected.borrow(), vec!["b".to_owned(), "c".to_owned()]);

    // The simulator the same way; back to where it is already, nothing is asked.
    editor.select_simulator(None);
    assert_eq!(editor.pending_switch(), None);
    let simulated = editor.simulator_choices()[0].id.clone();
    editor.select_simulator(Some(&simulated));
    assert_eq!(editor.pending_switch(), Some(PendingSwitch::Simulator(Some(simulated.clone()))));
    editor.cancel_switch();
    assert_eq!(editor.active_simulator_id(), None);
    assert!(fixture.source.0.borrow().is_empty());
    editor.select_simulator(Some(&simulated));
    block_on(editor.confirm_switch());
    assert_eq!(editor.active_simulator_id(), Some(simulated));
    assert_eq!(fixture.source.0.borrow().len(), 1);

    // A keyboard that goes takes the question with it.
    editor.select_keyboard("d");
    assert!(editor.pending_switch().is_some());
    fixture.replug(None);
    assert_eq!(fixture.editor.pending_switch(), None);
}

/// A read whose answers stop part-way says some controls couldn't be read — on connecting too, where a read that
/// went well says nothing.
#[test]
fn a_read_that_misses_controls_says_so() {
    let mut fixture = Fixture::new();
    fixture.device.identity.set(Some(KeyboardIdentity::new(6, 1, 10)));
    *fixture.device.actions.borrow_mut() = [(ControlId::Key(2), KeyAction::Media(MediaKey::MUTE))].into();
    *fixture.device.unread.borrow_mut() = [ControlId::Key(3)].into();
    fixture.plug(k8840());
    assert!(fixture.editor.is_ready());
    assert_eq!(fixture.editor.notice(), Some(Notice::ReadIncomplete));
    assert_eq!(caption(&fixture.editor, 2), ActionCaption::Media(MediaChoice::Mute));

    fixture.device.unread.borrow_mut().clear();
    fixture.read();
    assert_eq!(fixture.editor.notice(), Some(Notice::ReadComplete));
    fixture.device.fail_reads.set(Some(KeyboardDeviceError::NoReply));
    fixture.read();
    assert_eq!(fixture.editor.notice(), Some(Notice::ReadFailed));
}

/// A save to a keyboard that reads back says what reading back found; a change that reads back otherwise stays to be
/// saved.
#[test]
fn a_save_says_what_reading_back_found() {
    let mut fixture = Fixture::new();
    fixture.device.identity.set(Some(KeyboardIdentity::new(6, 1, 10)));
    fixture.plug(k8840());
    fixture.editor.select(ControlRef::key(1));
    fixture.editor.assign_media(MediaChoice::Mute);
    *fixture.device.actions.borrow_mut() = [(ControlId::Key(1), KeyAction::Media(MediaKey::MUTE))].into();
    fixture.save();
    assert_eq!(fixture.editor.notice(), Some(Notice::Saved { simulated: false }));
    assert!(!fixture.editor.has_unsaved_changes());

    // The keyboard still holds Mute.
    fixture.editor.assign_media(MediaChoice::VolumeUp);
    fixture.save();
    let editor = &fixture.editor;
    assert_eq!(editor.notice(), Some(Notice::SavedDiffers));
    assert!(editor.has_unsaved_changes());
    assert!(control(&editor.drawing().unwrap(), ControlRef::key(1)).is_changed);
    assert_eq!(caption(editor, 1), ActionCaption::Media(MediaChoice::VolumeUp));

    fixture.device.fail_reads.set(Some(KeyboardDeviceError::NoReply));
    fixture.save();
    assert_eq!(fixture.editor.notice(), Some(Notice::SavedUnchecked));
    assert!(!fixture.editor.has_unsaved_changes());
    assert_eq!(fixture.device.writes.borrow().len(), 3);
}

/// The saves a keyboard on USB took are counted — not those it read back otherwise or not at all, a failed one, or a
/// simulated keyboard's.
#[test]
fn saves_a_keyboard_took_are_counted() {
    let mut fixture = Fixture::new();
    fixture.device.identity.set(Some(KeyboardIdentity::new(6, 1, 10)));
    fixture.plug(k8840());
    fixture.editor.select(ControlRef::key(1));
    fixture.editor.assign_media(MediaChoice::Mute);
    *fixture.device.actions.borrow_mut() = [(ControlId::Key(1), KeyAction::Media(MediaKey::MUTE))].into();
    fixture.save();
    assert_eq!(fixture.editor.keyboard_saves(), 1);

    // Read back otherwise, then not at all.
    fixture.editor.assign_media(MediaChoice::VolumeUp);
    fixture.save();
    assert_eq!(fixture.editor.notice(), Some(Notice::SavedDiffers));
    fixture.device.fail_reads.set(Some(KeyboardDeviceError::NoReply));
    fixture.save();
    assert_eq!(fixture.editor.notice(), Some(Notice::SavedUnchecked));
    assert_eq!(fixture.editor.keyboard_saves(), 1);

    // An 8890 doesn't read back; a failed write isn't a save.
    let mut fixture = Fixture::new();
    fixture.plug(k8890());
    fixture.editor.set_lighting_mode(1);
    fixture.save();
    assert_eq!(fixture.editor.notice(), Some(Notice::Saved { simulated: false }));
    assert_eq!(fixture.editor.keyboard_saves(), 1);
    fixture.device.fail_write.set(Some(KeyboardDeviceError::WriteFailed { code: -7 }));
    fixture.editor.set_lighting_mode(2);
    fixture.save();
    assert_eq!(fixture.editor.keyboard_saves(), 1);

    // A simulated keyboard's save reaches no keyboard.
    fixture.device.fail_write.set(None);
    let simulated = fixture.editor.simulator_choices()[0].id.clone();
    fixture.editor.select_simulator(Some(&simulated));
    block_on(fixture.editor.confirm_switch());
    fixture.replug(Some(k8890()));
    fixture.editor.set_lighting_mode(1);
    fixture.save();
    assert_eq!(fixture.editor.notice(), Some(Notice::Saved { simulated: true }));
    assert_eq!(fixture.editor.keyboard_saves(), 1);

    // A debug build's try counts them as a keyboard's — the same saves, nothing more.
    fixture.editor.set_counts_simulator_saves(true);
    fixture.save();
    assert_eq!(fixture.editor.notice(), Some(Notice::NothingToSave));
    fixture.editor.set_lighting_mode(2);
    fixture.save();
    assert_eq!(fixture.editor.notice(), Some(Notice::Saved { simulated: true }));
    assert_eq!(fixture.editor.keyboard_saves(), 2);
}

/// A keyboard that answers with a type the app doesn't know is handled by the rule as before — from 12 up standard,
/// below 10 legacy — said to be untested once it is connected and read, in place of what the read said, for longer
/// than an error, and marked so in its information.
#[test]
fn an_untested_type_is_told_once_connected() {
    let mut fixture = Fixture::new();
    fixture.device.identity.set(Some(KeyboardIdentity::new(12, 2, 12)));
    fixture.plug(k8840());
    let editor = &fixture.editor;
    assert!(editor.is_ready() && fixture.device.reads.get() > 0);
    assert_eq!(editor.notice(), Some(Notice::UntestedFirmware(12)));
    assert!(Notice::UntestedFirmware(12).lifetime() > Notice::ReadFailed.lifetime());
    let info = editor.keyboard_info().unwrap();
    assert_eq!(info.firmware, Firmware::Reported { kind: 12, keys: 12, knobs: 2, is_known: false });
    assert_eq!(info.commands, InfoCommands::Standard);
    fixture.read();
    assert_eq!(fixture.editor.notice(), Some(Notice::ReadComplete));

    // Below 10 it is legacy; its read on connecting misses a control, but the untested type is what's said.
    *fixture.device.unread.borrow_mut() = [ControlId::Key(3)].into();
    fixture.device.identity.set(Some(KeyboardIdentity::new(12, 2, 2)));
    fixture.replug(Some(k8840()));
    let editor = &fixture.editor;
    assert!(editor.is_ready());
    assert_eq!(editor.notice(), Some(Notice::UntestedFirmware(2)));
    assert_eq!(editor.keyboard_info().unwrap().commands, InfoCommands::Legacy);
    fixture.device.unread.borrow_mut().clear();

    // A type the app knows says nothing of the kind.
    fixture.editor.dismiss_notice();
    fixture.device.identity.set(Some(KeyboardIdentity::new(12, 2, 11)));
    fixture.replug(Some(k8840()));
    let editor = &fixture.editor;
    assert!(editor.is_ready());
    assert_eq!(editor.notice(), None);
    let info = editor.keyboard_info().unwrap();
    assert_eq!(info.firmware, Firmware::Reported { kind: 11, keys: 12, knobs: 2, is_known: true });
    assert_eq!(info.commands, InfoCommands::Standard);
}

/// Every keyboard that says what it is is read as soon as it connects — legacy firmware as well as standard; one that
/// doesn't answer isn't read at all.
#[test]
fn identified_keyboards_are_read_on_connecting() {
    let mut fixture = Fixture::new();
    fixture.device.identity.set(Some(KeyboardIdentity::new(6, 1, 0)));
    *fixture.device.actions.borrow_mut() = [(ControlId::Key(2), KeyAction::Media(MediaKey::MUTE))].into();
    fixture.plug(k8840());
    let editor = &fixture.editor;
    assert!(editor.is_ready() && editor.reads_back());
    assert_eq!(fixture.device.reads.get(), 3);
    assert_eq!(editor.keyboard_info().unwrap().commands, InfoCommands::Legacy);
    assert_eq!(caption(editor, 2), ActionCaption::Media(MediaChoice::Mute));
    // A read on connecting that went well says nothing.
    assert_eq!(editor.notice(), None);

    fixture.device.identity.set(None);
    fixture.replug(Some(k8840()));
    let editor = &fixture.editor;
    assert!(editor.is_ready() && !editor.reads_back());
    assert_eq!(editor.keyboard_info().unwrap().commands, InfoCommands::Unidentified);
    assert_eq!(fixture.device.reads.get(), 3);
}

// 1.3.0

impl Fixture {
    /// A 6add1 standard keyboard, read: keys 1–4 mute, play/pause, stop and volume up.
    fn standard_keyboard() -> Self {
        let mut fixture = Self::new();
        fixture.device.identity.set(Some(KeyboardIdentity::new(6, 1, 10)));
        *fixture.device.actions.borrow_mut() = [
            (ControlId::Key(1), KeyAction::Media(MediaKey::MUTE)),
            (ControlId::Key(2), KeyAction::Media(MediaKey::PLAY_PAUSE)),
            (ControlId::Key(3), KeyAction::Media(MediaKey::STOP)),
            (ControlId::Key(4), KeyAction::Media(MediaKey::VOLUME_UP)),
        ]
        .into();
        fixture.plug(k8840());
        assert!(fixture.editor.is_ready() && fixture.device.reads.get() > 0);
        fixture
    }

    fn set_communication(&mut self, choice: CommunicationChoice) {
        let editor = self.editor.clone();
        self.run(async move { editor.set_current_communication(choice).await });
    }

    fn set_communication_of(&mut self, choice: CommunicationChoice, id: &str) {
        let (editor, id) = (self.editor.clone(), id.to_owned());
        self.run(async move { editor.set_communication(choice, &id).await });
    }
}

fn center(editor: &EditorModel, key: u8) -> LayoutPoint {
    let rect = control(&editor.drawing().unwrap(), ControlRef::key(key)).rect;
    LayoutPoint::new(rect.mid_x(), rect.mid_y())
}

fn media(choice: MediaChoice) -> ActionCaption {
    ActionCaption::Media(choice)
}

fn presses(text: &str) -> ActionCaption {
    ActionCaption::Presses(text.to_owned())
}

#[test]
fn a_key_dragged_onto_another_trades_actions() {
    let fixture = Fixture::standard_keyboard();
    let editor = &fixture.editor;
    editor.drag_began(center(editor, 1));
    editor.drag_moved(center(editor, 2));
    assert!(control(&editor.drawing().unwrap(), ControlRef::key(2)).is_drop_target);
    editor.drag_ended(center(editor, 2));
    assert_eq!(caption(editor, 1), media(MediaChoice::PlayPause));
    assert_eq!(caption(editor, 2), media(MediaChoice::Mute));
    assert_eq!(editor.selected_control(), Some(ControlRef::key(2)));
    assert!(editor.has_unsaved_changes());
}

#[test]
fn keys_chosen_together_move_together() {
    let fixture = Fixture::standard_keyboard();
    let editor = &fixture.editor;
    // 6add1 has three keys to a row: 1 2 3 over 4 5 6. A rectangle over 1 and 2.
    let (one, two) = (center(editor, 1), center(editor, 2));
    editor.drag_began(LayoutPoint::new(one.x, one.y - 80.0));
    editor.drag_ended(two);
    assert_eq!(editor.group_count(), 2);
    assert_eq!(editor.selected_control(), None);
    // Dragged one place right: 1 → 2, 2 → 3, and 3 fills the place 1 left.
    editor.drag_began(one);
    editor.drag_ended(two);
    assert_eq!(caption(editor, 1), media(MediaChoice::Stop));
    assert_eq!(caption(editor, 2), media(MediaChoice::Mute));
    assert_eq!(caption(editor, 3), media(MediaChoice::PlayPause));
    assert_eq!(editor.group_count(), 2);
    let grouped: Vec<ControlRef> =
        editor.drawing().unwrap().controls.iter().filter(|drawn| drawn.is_grouped).map(|drawn| drawn.control).collect();
    assert_eq!(grouped, [ControlRef::key(2), ControlRef::key(3)]);
    // Key 3 onto key 4 would put key 2 left of the keys, onto nothing.
    editor.drag_began(center(editor, 3));
    editor.drag_moved(center(editor, 4));
    let drawing = editor.drawing().unwrap();
    assert!(!drawing.controls.iter().any(|drawn| drawn.is_drop_target));
    assert_eq!(drawing.controls.iter().filter(|drawn| drawn.is_dragged).count(), 2);
    editor.drag_ended(center(editor, 4));
    assert_eq!(caption(editor, 2), media(MediaChoice::Mute));
    assert_eq!(editor.notice(), Some(Notice::CannotMoveThere));
    // Clear takes the keys chosen together; choosing one key alone ends the group.
    editor.clear_selected();
    assert_eq!(caption(editor, 2), ActionCaption::Nothing);
    assert_eq!(caption(editor, 3), ActionCaption::Nothing);
    editor.select(ControlRef::key(5));
    assert_eq!(editor.group_count(), 0);
}

#[test]
fn keys_typed_on_the_computer_go_to_the_selected_key() {
    // GTK's hardware key codes: the kernel's plus 8.
    const LEFT_CTRL: u32 = 29 + 8;
    const RIGHT_SHIFT: u32 = 54 + 8;
    const LEFT_SHIFT: u32 = 42 + 8;
    const KEY_A: u32 = 30 + 8;
    const KEY_C: u32 = 46 + 8;
    const KEY_S: u32 = 31 + 8;
    const KEYPAD_EQUAL: u32 = 117 + 8;
    let fixture = Fixture::standard_keyboard();
    let editor = &fixture.editor;
    editor.select(ControlRef::key(5));
    // Not while typing is off.
    editor.typed_key_down(KEY_A);
    assert!(!editor.has_unsaved_changes());
    editor.set_typing_keys(true);
    // Left Ctrl and C, then right Shift alone.
    editor.typed_key_down(LEFT_CTRL);
    editor.typed_key_down(KEY_C);
    editor.typed_key_up(KEY_C);
    editor.typed_key_up(LEFT_CTRL);
    assert_eq!(caption(editor, 5), presses("Ctrl+C"));
    editor.select(ControlRef::key(6));
    editor.typed_key_down(RIGHT_SHIFT);
    editor.typed_key_up(RIGHT_SHIFT);
    assert_eq!(caption(editor, 6), presses("RShift"));
    // A key typed with no modifier does not stop a modifier pressed after it from counting alone.
    editor.select(ControlRef::key(4));
    editor.typed_key_down(KEY_A);
    editor.typed_key_up(KEY_A);
    assert_eq!(caption(editor, 4), presses("A"));
    editor.select(ControlRef::key(3));
    editor.typed_key_down(LEFT_CTRL);
    editor.typed_key_up(LEFT_CTRL);
    assert_eq!(caption(editor, 3), presses("Ctrl"));
    // Two modifiers held together, with a key.
    editor.select(ControlRef::key(2));
    editor.typed_key_down(LEFT_CTRL);
    editor.typed_key_down(LEFT_SHIFT);
    editor.typed_key_down(KEY_S);
    editor.typed_key_up(LEFT_SHIFT);
    editor.typed_key_up(LEFT_CTRL);
    assert_eq!(caption(editor, 2), presses("Ctrl+Shift+S"));
    // Keypad = has no usage the keyboard takes.
    editor.typed_key_down(KEYPAD_EQUAL);
    assert_eq!(editor.notice(), Some(Notice::KeyNotTaken));
    // Another page ends it.
    editor.set_tab(EditorTab::Media);
    assert!(!editor.is_typing_keys());
}

#[test]
fn the_8890s_extensions_are_set_per_report_id() {
    let mut fixture = Fixture::new();
    fixture.plug(k8890());
    let editor = fixture.editor.clone();
    editor.choose_arrangement(6, 3, 1, 0);
    let model = KeyboardModel::K8890 { usb: KeyboardFamily::K8890_USB, report_id: 3 };
    assert_eq!(*fixture.options.known.borrow(), [model]);
    let settings = editor.keyboard_settings();
    let KeyboardSettingsKind::K8890 { report_id: 3, prevents_lighting_key_repeat: true, extensions } =
        &settings[0].kind
    else {
        panic!("no 8890 settings: {settings:?}");
    };
    assert_eq!(
        extensions.iter().map(|setting| setting.availability).collect::<Vec<_>>(),
        [ExtensionAvailability::Tested, ExtensionAvailability::Tested]
    );
    assert!(extensions.iter().all(|setting| setting.is_on));
    assert_eq!(editor.media_choices().len(), 21);
    assert_eq!(editor.more_keys().len(), 12);

    let id = settings[0].id.clone();
    editor.set_extension(KeyExtension::MediaKeys, false, &id);
    editor.set_extension(KeyExtension::FunctionKeys, false, &id);
    assert_eq!(editor.media_choices().len(), 6);
    assert!(editor.more_keys().is_empty());
    editor.set_prevents_lighting_key_repeat(false, &id);
    assert!(!editor.prevents_lighting_key_repeat());
    let kept = fixture.options.kept.borrow()[&model];
    assert!(!kept.is_on(domain::K8890Extension::MediaKeys) && !kept.prevents_lighting_key_repeat);
}

/// The 1189:8840 of issue #3: type 77, legacy records.
#[test]
fn an_untried_type_is_read_in_the_format_it_answers() {
    let mut fixture = Fixture::new();
    fixture.device.identity.set(Some(KeyboardIdentity::new(3, 1, 77)));
    fixture.device.silent_formats.borrow_mut().push(RecordFormat::Standard);
    fixture.plug(k8840());
    let info = fixture.editor.keyboard_info().unwrap();
    assert_eq!(info.commands, InfoCommands::Legacy);
    let communication = info.communication.unwrap();
    assert_eq!(communication.choice, CommunicationChoice::Automatic);
    assert_eq!(communication.in_use, Some(CommunicationFormat::Legacy));
    assert_eq!(communication.settlement, Some(CommunicationSettlement::Answered));
    assert_eq!(fixture.editor.notice(), Some(Notice::UntestedFirmware(77)));

    // Chosen in Keyboard Information: read again at once, in the standard records.
    let reads = fixture.device.reads.get();
    fixture.set_communication(CommunicationChoice::Standard);
    assert!(fixture.editor.is_ready() && fixture.device.reads.get() > reads);
    assert_eq!(fixture.device.read_formats.borrow().last(), Some(&RecordFormat::Standard));
    let info = fixture.editor.keyboard_info().unwrap();
    assert_eq!(info.commands, InfoCommands::Standard);
    assert_eq!(info.communication.unwrap().settlement, Some(CommunicationSettlement::Chosen));
    let model = KeyboardModel::Identified { usb: k8840().usb, identity: KeyboardIdentity::new(3, 1, 77) };
    assert_eq!(fixture.options.kept.borrow()[&model].record_format, RecordFormatChoice::Standard);
}

#[test]
fn changing_the_communication_asks_first_with_changes_not_saved() {
    let mut fixture = Fixture::standard_keyboard();
    fixture.editor.select(ControlRef::key(1));
    fixture.editor.press(key(A));
    fixture.set_communication(CommunicationChoice::Legacy);
    assert_eq!(fixture.editor.pending_switch(), Some(PendingSwitch::Communication(CommunicationChoice::Legacy)));
    assert_eq!(fixture.editor.keyboard_info().unwrap().communication.unwrap().choice, CommunicationChoice::Automatic);
    let editor = fixture.editor.clone();
    fixture.run(async move { editor.confirm_switch().await });
    assert!(fixture.editor.is_ready());
    assert_eq!(fixture.editor.keyboard_info().unwrap().commands, InfoCommands::Legacy);
    assert!(!fixture.editor.has_unsaved_changes());
}

#[test]
fn a_read_that_fails_in_a_guessed_format_points_at_the_choice() {
    let mut fixture = Fixture::new();
    fixture.device.identity.set(Some(KeyboardIdentity::new(3, 1, 77)));
    fixture.device.silent_formats.borrow_mut().extend([RecordFormat::Standard, RecordFormat::Legacy]);
    fixture.device.fail_reads.set(Some(KeyboardDeviceError::NoReply));
    fixture.plug(k8840());
    assert_eq!(fixture.editor.notice(), Some(Notice::ReadFailedTryOtherFormat));
    assert_eq!(
        fixture.editor.keyboard_info().unwrap().communication.unwrap().settlement,
        Some(CommunicationSettlement::Unanswered)
    );
}

/// The 514C:8850 read in legacy records answers fewer than asked: in a chosen format that points at the choice, not at
/// the controls left unread.
#[test]
fn a_short_read_in_a_chosen_format_points_at_the_choice() {
    let mut fixture = Fixture::standard_keyboard();
    fixture.device.unread.borrow_mut().insert(ControlId::Key(6));
    fixture.set_communication(CommunicationChoice::Legacy);
    assert_eq!(fixture.editor.notice(), Some(Notice::ReadFailedTryOtherFormat));
    assert_eq!(
        fixture.editor.keyboard_info().unwrap().communication.unwrap().settlement,
        Some(CommunicationSettlement::Chosen)
    );
    // By the type again, the same short read is only that.
    fixture.set_communication(CommunicationChoice::Automatic);
    assert_eq!(
        fixture.editor.keyboard_info().unwrap().communication.unwrap().settlement,
        Some(CommunicationSettlement::ByType)
    );
    fixture.read();
    assert_eq!(fixture.editor.notice(), Some(Notice::ReadIncomplete));
}

/// Trying a setting on the simulator changes no real keyboard's: the simulated keyboard is listed apart, with options
/// of its own that are never saved.
#[test]
fn the_simulators_options_are_its_own() {
    let identity = KeyboardIdentity::new(3, 1, 77);
    let model = KeyboardModel::Identified { usb: k8840().usb, identity };
    let options = Options { known: RefCell::new(vec![model]), ..Options::default() };
    let simulated = SimulatedModel::all().into_iter().find(|model| model.id() == "8890-3").unwrap();
    let source = FakeSource(RefCell::new(vec![KeyboardSource::Simulated(simulated)]));
    let device = FakeDevice::default();
    device.identity.set(Some(identity));
    device.silent_formats.borrow_mut().push(RecordFormat::Standard);
    let mut fixture = Fixture::with(device, options, source);
    fixture.plug(k8840());
    let settings = fixture.editor.keyboard_settings();
    assert_eq!(
        settings.iter().map(|keyboard| keyboard.id.clone()).collect::<Vec<_>>(),
        [model.storage_key(), format!("simulator:{}", model.storage_key())]
    );
    assert_eq!(settings.iter().map(|keyboard| keyboard.is_connected).collect::<Vec<_>>(), [false, true]);
    assert_eq!(*fixture.options.known.borrow(), [model]);

    fixture.set_communication(CommunicationChoice::Standard);
    let info = fixture.editor.keyboard_info().unwrap();
    assert_eq!(info.communication.unwrap().settlement, Some(CommunicationSettlement::Chosen));
    assert_eq!(info.commands, InfoCommands::Standard);
    assert!(fixture.options.kept.borrow().is_empty());
    let KeyboardSettingsKind::Identified { communication: real, .. } = &fixture.editor.keyboard_settings()[0].kind
    else {
        panic!("no settings for the real keyboard");
    };
    assert_eq!(real.choice, CommunicationChoice::Automatic);
    // The real keyboard's own entry is set apart, and saved.
    fixture.set_communication_of(CommunicationChoice::Legacy, &model.storage_key());
    assert_eq!(fixture.options.kept.borrow()[&model].record_format, RecordFormatChoice::Legacy);
    assert_eq!(fixture.editor.keyboard_info().unwrap().commands, InfoCommands::Standard);
}
