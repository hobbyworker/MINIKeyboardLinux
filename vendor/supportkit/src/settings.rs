//! Where the sections keep what they remember — the user's own share message, the thank-you note's switch — in
//! the app's own settings, under keys the app chooses. Missing means "as at first". SupportKitApple's `SupportSettings` and
//! SupportKitWin's `ISupportSettings`: the same seven calls.

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value};

/// The app's settings, as the sections read and write them. A value of another kind reads as missing.
pub trait SupportSettings {
    /// The text under `key`.
    fn string(&self, key: &str) -> Option<String>;
    /// Keeps `value` under `key`.
    fn set_string(&self, key: &str, value: &str);
    /// The switch under `key`.
    fn bool(&self, key: &str) -> Option<bool>;
    /// Keeps `value` under `key`.
    fn set_bool(&self, key: &str, value: bool);
    /// The number under `key`.
    fn int(&self, key: &str) -> Option<i64>;
    /// Keeps `value` under `key`.
    fn set_int(&self, key: &str, value: i64);
    /// Forgets `key` — as at first.
    fn remove(&self, key: &str);
}

/// The values in memory — for tests, and for an app that keeps nothing between runs.
#[derive(Debug, Default)]
pub struct MemorySettings {
    values: RefCell<Map<String, Value>>,
}

impl MemorySettings {
    /// Nothing kept yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// Nothing kept.
    pub fn is_empty(&self) -> bool {
        self.values.borrow().is_empty()
    }
}

impl SupportSettings for MemorySettings {
    fn string(&self, key: &str) -> Option<String> {
        read_string(&self.values.borrow(), key)
    }

    fn set_string(&self, key: &str, value: &str) {
        self.values.borrow_mut().insert(key.to_owned(), Value::from(value));
    }

    fn bool(&self, key: &str) -> Option<bool> {
        self.values.borrow().get(key).and_then(Value::as_bool)
    }

    fn set_bool(&self, key: &str, value: bool) {
        self.values.borrow_mut().insert(key.to_owned(), Value::from(value));
    }

    fn int(&self, key: &str) -> Option<i64> {
        self.values.borrow().get(key).and_then(Value::as_i64)
    }

    fn set_int(&self, key: &str, value: i64) {
        self.values.borrow_mut().insert(key.to_owned(), Value::from(value));
    }

    fn remove(&self, key: &str) {
        self.values.borrow_mut().remove(key);
    }
}

/// The values in a small JSON file of their own, written on every change — for an app with no settings store to hand the
/// sections. A file that can't be read starts empty.
#[derive(Debug)]
pub struct JsonFileSettings {
    path: PathBuf,
    values: RefCell<Map<String, Value>>,
}

impl JsonFileSettings {
    /// The values kept in `path` (created at the first change).
    pub fn load(path: impl Into<PathBuf>) -> Self {
        let path = path.into();
        let values = fs::read(&path).ok().and_then(|bytes| serde_json::from_slice(&bytes).ok()).unwrap_or_default();
        Self { path, values: RefCell::new(values) }
    }

    /// Where the values are kept.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Every key and its value, as the file has them — to show what the sections left behind.
    pub fn values(&self) -> Map<String, Value> {
        self.values.borrow().clone()
    }

    /// As at first: everything the sections kept goes.
    pub fn clear(&self) {
        self.values.borrow_mut().clear();
        self.save();
    }

    fn change(&self, change: impl FnOnce(&mut Map<String, Value>)) {
        change(&mut self.values.borrow_mut());
        self.save();
    }

    /// Written whole to a file beside it, then put in its place — a crash never leaves half a file.
    fn save(&self) {
        let Ok(json) = serde_json::to_vec_pretty(&*self.values.borrow()) else { return };
        if let Some(directory) = self.path.parent() {
            let _ = fs::create_dir_all(directory);
        }
        let partial = self.path.with_extension("json.partial");
        if fs::write(&partial, json).is_ok() {
            let _ = fs::rename(&partial, &self.path);
        }
    }
}

impl SupportSettings for JsonFileSettings {
    fn string(&self, key: &str) -> Option<String> {
        read_string(&self.values.borrow(), key)
    }

    fn set_string(&self, key: &str, value: &str) {
        self.change(|values| {
            values.insert(key.to_owned(), Value::from(value));
        });
    }

    fn bool(&self, key: &str) -> Option<bool> {
        self.values.borrow().get(key).and_then(Value::as_bool)
    }

    fn set_bool(&self, key: &str, value: bool) {
        self.change(|values| {
            values.insert(key.to_owned(), Value::from(value));
        });
    }

    fn int(&self, key: &str) -> Option<i64> {
        self.values.borrow().get(key).and_then(Value::as_i64)
    }

    fn set_int(&self, key: &str, value: i64) {
        self.change(|values| {
            values.insert(key.to_owned(), Value::from(value));
        });
    }

    fn remove(&self, key: &str) {
        self.change(|values| {
            values.remove(key);
        });
    }
}

fn read_string(values: &Map<String, Value>, key: &str) -> Option<String> {
    values.get(key).and_then(Value::as_str).map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each kind kept and read back; missing is None, so is a value of another kind; removed is as at first.
    fn keeps_each_kind(settings: &dyn SupportSettings) {
        assert_eq!(settings.string("message"), None);
        settings.set_string("message", "hi");
        settings.set_bool("asks", false);
        settings.set_int("count", 3);
        assert_eq!(settings.string("message").as_deref(), Some("hi"));
        assert_eq!(settings.bool("asks"), Some(false));
        assert_eq!(settings.int("count"), Some(3));
        assert_eq!(settings.string("count"), None);
        assert_eq!(settings.bool("message"), None);
        settings.remove("message");
        assert_eq!(settings.string("message"), None);
    }

    #[test]
    fn memory_keeps_each_kind() {
        keeps_each_kind(&MemorySettings::new());
    }

    /// A file is written on every change and reads the same when loaded again; one that can't be read starts empty.
    #[test]
    fn a_file_keeps_each_kind_across_loads() {
        let directory = std::env::temp_dir().join(format!("supportkit-settings-{}", std::process::id()));
        let path = directory.join("values.json");
        let _ = fs::remove_dir_all(&directory);
        let settings = JsonFileSettings::load(&path);
        keeps_each_kind(&settings);
        let again = JsonFileSettings::load(&path);
        assert_eq!(again.int("count"), Some(3));
        assert_eq!(again.bool("asks"), Some(false));
        again.clear();
        assert!(JsonFileSettings::load(&path).values().is_empty());
        fs::write(&path, b"not json").unwrap();
        assert!(JsonFileSettings::load(&path).values().is_empty());
        let _ = fs::remove_dir_all(&directory);
    }
}
