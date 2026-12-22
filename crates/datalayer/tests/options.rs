//! Each keyboard's options in the settings file.

use std::fs;
use std::path::PathBuf;

use datalayer::FileKeyboardOptions;
use domain::ports::KeyboardOptionsRepository;
use domain::*;

/// A settings file of its own for each test, in the system's temporary directory.
fn file(name: &str, contents: Option<&str>) -> PathBuf {
    let directory = std::env::temp_dir().join(format!("minikeyboard-options-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory).unwrap();
    let path = directory.join("settings.json");
    if let Some(contents) = contents {
        fs::write(&path, contents).unwrap();
    }
    path
}

fn k8890(report_id: u8) -> KeyboardModel {
    KeyboardModel::K8890 { usb: KeyboardFamily::K8890_USB, report_id }
}

#[test]
fn the_workaround_before_1_3_0_is_where_each_8890_starts() {
    let path = file("legacy", Some(r#"{"language": "ko", "prevent_lighting_key_repeat": false}"#));
    let store = FileKeyboardOptions::new(&path);
    assert!(!store.options(&k8890(3)).prevents_lighting_key_repeat);
    assert!(!store.options(&k8890(0)).prevents_lighting_key_repeat);
    let mut options = store.options(&k8890(0));
    options.prevents_lighting_key_repeat = true;
    store.save(&options, &k8890(0));
    assert!(store.options(&k8890(0)).prevents_lighting_key_repeat);
    assert!(!store.options(&k8890(3)).prevents_lighting_key_repeat);
    // What else the file keeps stays.
    let kept: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(kept["language"], "ko");
    assert_eq!(kept["prevent_lighting_key_repeat"], false);
}

/// Only what differs from where a keyboard starts is kept, so a later default reaches those who never set it.
#[test]
fn only_what_was_set_is_kept() {
    let path = file("set", None);
    let store = FileKeyboardOptions::new(&path);
    let model = k8890(3);
    let mut options = store.options(&model);
    options.set(K8890Extension::MediaKeys, false);
    store.save(&options, &model);
    let kept: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    let kept = kept["KeyboardOptions.1189:8890/r3"].as_object().unwrap();
    assert_eq!(kept.keys().collect::<Vec<_>>(), ["mediaKeys"]);
    assert_eq!(store.options(&model), options);
}

#[test]
fn a_chosen_format_is_kept_by_name() {
    let path = file("format", None);
    let store = FileKeyboardOptions::new(&path);
    let model =
        KeyboardModel::Identified { usb: UsbIdentity::new(0x1189, 0x8840), identity: KeyboardIdentity::new(3, 1, 77) };
    let mut options = store.options(&model);
    options.record_format = RecordFormatChoice::Legacy;
    store.save(&options, &model);
    let kept: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(kept["KeyboardOptions.1189:8840/3-1-77"]["recordFormat"], "legacy");
    assert_eq!(store.options(&model).record_format, RecordFormatChoice::Legacy);
}

#[test]
fn known_keyboards_are_kept_once() {
    let store = FileKeyboardOptions::new(file("known", None));
    let model =
        KeyboardModel::Identified { usb: UsbIdentity::new(0x1189, 0x8840), identity: KeyboardIdentity::new(3, 1, 77) };
    store.remember(&model);
    store.remember(&model);
    store.remember(&k8890(3));
    assert_eq!(store.known_models(), [model, k8890(3)]);
}

#[test]
fn connecting_a_keyboard_leaves_a_file_that_cannot_be_read_alone() {
    let broken = r#"{ "language": "ko", "prevent_lighting_key_repeat": false, }"#;
    let path = file("broken", Some(broken));
    let store = FileKeyboardOptions::new(&path);
    store.remember(&k8890(3));
    assert_eq!(fs::read_to_string(&path).unwrap(), broken);

    // Something the user sets is kept all the same.
    let mut options = store.options(&k8890(3));
    options.prevents_lighting_key_repeat = false;
    store.save(&options, &k8890(3));
    assert!(!store.options(&k8890(3)).prevents_lighting_key_repeat);
}
