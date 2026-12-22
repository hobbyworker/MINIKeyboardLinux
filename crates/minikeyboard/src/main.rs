//! The composition root: the one place that knows the concrete repositories. Everything else depends on the
//! domain's ports.
//!
//! The app's ID, name and links are the project's own, matching the desktop file, metainfo and icons in `data/`.
//! A fork gives its own through the build's environment — `MINIKEYBOARD_APP_ID`, `MINIKEYBOARD_APP_NAME` and the
//! rest below.

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::{Rc, Weak};

use domain::ports::{
    KeyboardConnectionRepository, KeyboardDeviceRepository, KeyboardOptionsRepository, LayoutProfileRepository,
};
use domain::usecases::*;
use presentation::{DeviceLogModel, EditorDependencies, EditorModel};
use ui::{AppInfo, Launch, SponsorLinks};

/// A build-time value, or the default.
macro_rules! brand {
    ($name:literal, $default:expr) => {
        match option_env!($name) {
            Some(value) if !value.is_empty() => value,
            _ => $default,
        }
    };
}

const APP_ID: &str = brand!("MINIKEYBOARD_APP_ID", "me.hobbyworker.MINIKeyboard");
const APP_NAME: &str = brand!("MINIKEYBOARD_APP_NAME", "MINIKeyboard");
const COPYRIGHT: &str = brand!("MINIKEYBOARD_COPYRIGHT", "© 2026 hobbyworker");
const WEBSITE: &str = brand!("MINIKEYBOARD_WEBSITE", "https://github.com/hobbyworker/MINIKeyboardLinux");
const ISSUE_URL: &str = brand!("MINIKEYBOARD_ISSUE_URL", "https://github.com/hobbyworker/MINIKeyboardLinux/issues");
/// The new-version notice's feed — off unless a build gives one; the app's own builds leave updates to Flatpak.
const UPDATE_FEED: &str = brand!("MINIKEYBOARD_UPDATE_FEED", "");
/// Where the translations are installed; `MINIKEYBOARD_LOCALE_DIR` at run time wins, for trying a build.
const LOCALE_DIR: &str = brand!("MINIKEYBOARD_LOCALE_DIR", "/usr/share/locale");
/// Preferences ▸ Sponsor's links — in a build with the `sponsor` feature only (the app's own builds).
const GITHUB_SPONSORS: &str = brand!("MINIKEYBOARD_GITHUB_SPONSORS", "https://github.com/sponsors/hobbyworker");
const KOFI: &str = brand!("MINIKEYBOARD_KOFI", "https://ko-fi.com/hobbyworker");
/// The site Share sends, in the interface's language.
const SHARE_SITE: &str = brand!("MINIKEYBOARD_SHARE_SITE", "https://mini-kb.hobbyworker.me");

fn optional(value: &str) -> Option<String> {
    (!value.is_empty()).then(|| value.to_owned())
}

fn main() -> gtk::glib::ExitCode {
    let config = gtk::glib::user_config_dir().join(APP_ID);
    let launch = Launch {
        info: AppInfo {
            id: APP_ID.to_owned(),
            name: APP_NAME.to_owned(),
            version: env!("CARGO_PKG_VERSION").to_owned(),
            copyright: optional(COPYRIGHT),
            website: optional(WEBSITE),
            issue_url: optional(ISSUE_URL),
            update_feed: optional(UPDATE_FEED),
            sponsor: cfg!(feature = "sponsor").then(|| SponsorLinks {
                github_sponsors: GITHUB_SPONSORS.to_owned(),
                kofi: KOFI.to_owned(),
                site: SHARE_SITE.trim_end_matches('/').to_owned(),
            }),
        },
        text_domain: "minikeyboard".to_owned(),
        locale_dir: std::env::var_os("MINIKEYBOARD_LOCALE_DIR")
            .map_or_else(|| PathBuf::from(LOCALE_DIR), PathBuf::from),
        settings_path: config.join("settings.json"),
        support_path: config.join("support.json"),
    };
    // First: the language, before any thread starts.
    let settings = ui::prepare(&launch);

    let log = datalayer::DeviceLogStore::new();
    let profiles: Rc<dyn LayoutProfileRepository> =
        Rc::new(datalayer::FileLayoutProfiles::new(config.join("layouts.json")));
    // Each keyboard's options, in the same file as the interface's choices.
    let options: Rc<dyn KeyboardOptionsRepository> =
        Rc::new(datalayer::FileKeyboardOptions::new(launch.settings_path.clone()));
    // Preferences ▸ Keyboards ▸ the 1189:8890's Firmware Workarounds, for the keyboard connected — asked at every
    // write, of the editor made below.
    let editor_cell: Rc<RefCell<Weak<EditorModel>>> = Rc::default();
    let prevents_lighting_key_repeat: Rc<dyn Fn() -> bool> = {
        let editor = editor_cell.clone();
        Rc::new(move || editor.borrow().upgrade().is_none_or(|editor| editor.prevents_lighting_key_repeat()))
    };
    let (connection, device, keyboard_source) =
        connect(&log, config.join("selected-keyboard"), prevents_lighting_key_repeat);

    let editor = EditorModel::new(EditorDependencies {
        observe_connection: ObserveConnectionUseCase::new(connection.clone()),
        retry_connection: RetryConnectionUseCase::new(connection.clone()),
        identify_keyboard: IdentifyKeyboardUseCase::new(device.clone()).with_options(options.clone()),
        resolve_layout: ResolveLayoutUseCase::new(profiles.clone()),
        choose_layout: ChooseLayoutUseCase::new(profiles),
        read_keyboard: ReadKeyboardUseCase::new(device.clone()),
        save_keyboard: SaveKeyboardUseCase::new(device),
        keyboard_source,
        attached_keyboards: Some((
            ObserveAttachedKeyboardsUseCase::new(connection.clone()),
            SelectKeyboardUseCase::new(connection),
        )),
        keyboard_options: Some(KeyboardOptionsUseCase::new(options)),
    });
    *editor_cell.borrow_mut() = Rc::downgrade(&editor);
    // A debug build given MINIKEYBOARD_COUNT_SIMULATOR_SAVES=1 counts the simulator's saves too — for trying what a build
    // does after a save without a keyboard.
    if cfg!(debug_assertions) && std::env::var("MINIKEYBOARD_COUNT_SIMULATOR_SAVES").as_deref() == Ok("1") {
        editor.set_counts_simulator_saves(true);
    }
    let device_log = DeviceLogModel::new(DeviceLogUseCase::new(Rc::new(log)));
    ui::run(launch, settings, editor, device_log)
}

type Repositories =
    (Rc<dyn KeyboardConnectionRepository>, Rc<dyn KeyboardDeviceRepository>, Option<KeyboardSourceUseCase>);

/// The keyboard on USB or a simulated one, switched from the Simulator menu. A debug build starts on a simulated
/// keyboard when `MINIKEYBOARD_SIMULATED_KEYBOARD` names one (a `SimulatedModel` ID, e.g. `8890-3`). The keyboard
/// on USB chosen last time is kept in `selected_keyboard`.
fn connect(
    log: &datalayer::DeviceLogStore,
    selected_keyboard: PathBuf,
    prevents_lighting_key_repeat: Rc<dyn Fn() -> bool>,
) -> Repositories {
    let initial = if cfg!(debug_assertions) {
        std::env::var("MINIKEYBOARD_SIMULATED_KEYBOARD")
            .ok()
            .and_then(|id| domain::SimulatedModel::all().into_iter().find(|model| model.id() == id))
            .map_or(domain::KeyboardSource::Hardware, domain::KeyboardSource::Simulated)
    } else {
        domain::KeyboardSource::Hardware
    };
    let source = Rc::new(datalayer::KeyboardSourceSwitch::new(log.clone(), initial, selected_keyboard));
    let device = Rc::new(
        datalayer::KeyboardDevice::new(source.clone(), log.clone())
            .with_lighting_repeat_guard(prevents_lighting_key_repeat),
    );
    (source.clone(), device, Some(KeyboardSourceUseCase::new(source)))
}
