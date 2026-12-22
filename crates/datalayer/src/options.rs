use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use domain::ports::KeyboardOptionsRepository;
use domain::{K8890Extension, KeyboardModel, KeyboardOptions, RecordFormatChoice};

/// Each keyboard's options in the settings file under "KeyboardOptions.<model>" ([`KeyboardModel::storage_key`]) —
/// only what the user set; the rest is what the keyboard starts with — and the keyboards connected before under
/// "KnownKeyboards". Before 1.3.0 the 8890's workaround was one setting for every keyboard,
/// "prevent_lighting_key_repeat": a keyboard that has no value of its own starts from it.
///
/// The file is shared with the interface's choices, so every write reads it first and changes only its own keys. A
/// file that can't be read is treated as empty, and only something the user sets replaces it; a write that fails is
/// dropped.
#[derive(Clone, Debug)]
pub struct FileKeyboardOptions {
    path: PathBuf,
}

/// What is kept: a value for each option set, none for the others.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Stored {
    #[serde(skip_serializing_if = "Option::is_none")]
    record_format: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    prevents_lighting_key_repeat: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    function_keys: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    media_keys: Option<bool>,
}

impl FileKeyboardOptions {
    /// The one setting before 1.3.0.
    pub const LEGACY_LIGHTING_KEY_REPEAT_KEY: &str = "prevent_lighting_key_repeat";
    const KNOWN_KEY: &str = "KnownKeyboards";

    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    fn load(&self) -> Map<String, Value> {
        fs::read(&self.path).ok().and_then(|bytes| serde_json::from_slice(&bytes).ok()).unwrap_or_default()
    }

    /// Whether there is a file whose settings can't be read — one edited by hand with a slip in it, say.
    fn is_unreadable(&self) -> bool {
        match fs::read(&self.path) {
            Ok(bytes) => serde_json::from_slice::<Map<String, Value>>(&bytes).is_err(),
            Err(error) => error.kind() != ErrorKind::NotFound,
        }
    }

    fn write(&self, all: &Map<String, Value>) {
        let Ok(json) = serde_json::to_vec_pretty(all) else { return };
        if let Some(directory) = self.path.parent() {
            let _ = fs::create_dir_all(directory);
        }
        // Written beside and moved over, so a crash never leaves half a file.
        let partial = self.path.with_extension("json.partial");
        if fs::write(&partial, json).is_ok() {
            let _ = fs::rename(&partial, &self.path);
        }
    }

    fn key(model: &KeyboardModel) -> String {
        format!("KeyboardOptions.{}", model.storage_key())
    }

    /// What a keyboard starts with, before anything set for it.
    fn baseline(all: &Map<String, Value>, model: &KeyboardModel) -> KeyboardOptions {
        let mut options = KeyboardOptions::defaults(model);
        if let Some(legacy) = all.get(Self::LEGACY_LIGHTING_KEY_REPEAT_KEY).and_then(Value::as_bool) {
            options.prevents_lighting_key_repeat = legacy;
        }
        options
    }

    fn stored(all: &Map<String, Value>, model: &KeyboardModel) -> Option<Stored> {
        serde_json::from_value(all.get(&Self::key(model))?.clone()).ok()
    }

    fn known(all: &Map<String, Value>) -> Vec<String> {
        all.get(Self::KNOWN_KEY)
            .and_then(Value::as_array)
            .map(|known| known.iter().filter_map(|key| key.as_str().map(str::to_owned)).collect())
            .unwrap_or_default()
    }
}

impl KeyboardOptionsRepository for FileKeyboardOptions {
    fn options(&self, model: &KeyboardModel) -> KeyboardOptions {
        let all = self.load();
        let mut options = Self::baseline(&all, model);
        let Some(stored) = Self::stored(&all, model) else { return options };
        if let Some(format) = stored.record_format.as_deref().and_then(RecordFormatChoice::from_storage_name) {
            options.record_format = format;
        }
        if let Some(value) = stored.prevents_lighting_key_repeat {
            options.prevents_lighting_key_repeat = value;
        }
        if let Some(value) = stored.function_keys {
            options.set(K8890Extension::FunctionKeys, value);
        }
        if let Some(value) = stored.media_keys {
            options.set(K8890Extension::MediaKeys, value);
        }
        options
    }

    /// Keeps what differs from what the keyboard would start with, and what was kept before — so a default that
    /// changes in a later version changes for those who never set it.
    fn save(&self, options: &KeyboardOptions, model: &KeyboardModel) {
        let mut all = self.load();
        let start = Self::baseline(&all, model);
        let mut stored = Self::stored(&all, model).unwrap_or_default();
        if options.record_format != start.record_format || stored.record_format.is_some() {
            stored.record_format = Some(options.record_format.storage_name().to_owned());
        }
        if options.prevents_lighting_key_repeat != start.prevents_lighting_key_repeat
            || stored.prevents_lighting_key_repeat.is_some()
        {
            stored.prevents_lighting_key_repeat = Some(options.prevents_lighting_key_repeat);
        }
        for (extension, field) in [
            (K8890Extension::FunctionKeys, &mut stored.function_keys),
            (K8890Extension::MediaKeys, &mut stored.media_keys),
        ] {
            if options.is_on(extension) != start.is_on(extension) || field.is_some() {
                *field = Some(options.is_on(extension));
            }
        }
        let Ok(value) = serde_json::to_value(&stored) else { return };
        all.insert(Self::key(model), value);
        self.write(&all);
    }

    fn known_models(&self) -> Vec<KeyboardModel> {
        Self::known(&self.load()).iter().filter_map(|key| KeyboardModel::from_storage_key(key)).collect()
    }

    fn remember(&self, model: &KeyboardModel) {
        // Connecting a keyboard is no reason to replace settings that could still be put right.
        if self.is_unreadable() {
            return;
        }
        let mut all = self.load();
        let mut known = Self::known(&all);
        let key = model.storage_key();
        if known.contains(&key) {
            return;
        }
        known.push(key);
        all.insert(Self::KNOWN_KEY.to_owned(), Value::from(known));
        self.write(&all);
    }
}
