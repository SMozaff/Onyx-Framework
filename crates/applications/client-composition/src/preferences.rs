//! Non-secret per-application preferences (Q-14, approved 2026-12-15).
//!
//! Preferences live in a separate `preferences.json` file under the app's own
//! OS application-data directory, outside authentication/session records and
//! the OS keyring. A missing, corrupt, unreadable, unsupported-version or
//! unknown-valued file resolves to documented defaults and never signs the
//! user out or blocks startup.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

/// Current preference file schema version.
pub const SCHEMA_VERSION: u64 = 1;

/// File name inside the per-application data directory.
pub const FILE_NAME: &str = "preferences.json";

/// Supported UI languages. Unknown values resolve to [`Language::En`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Language {
    /// English (left-to-right).
    #[default]
    En,
    /// Persian/Farsi (right-to-left).
    Fa,
}

impl Language {
    /// Parses only the approved locale tags.
    pub fn from_tag(tag: &str) -> Option<Self> {
        match tag {
            "en" => Some(Self::En),
            "fa" => Some(Self::Fa),
            _ => None,
        }
    }

    /// Canonical persisted tag.
    pub fn as_tag(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Fa => "fa",
        }
    }

    /// Whether the language uses right-to-left presentation.
    pub fn is_rtl(self) -> bool {
        matches!(self, Self::Fa)
    }
}

/// Supported presentation themes. Unknown values resolve to [`Theme::Light`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Theme {
    /// Light palette.
    #[default]
    Light,
    /// Dark palette.
    Dark,
}

impl Theme {
    /// Parses only the approved theme tags.
    pub fn from_tag(tag: &str) -> Option<Self> {
        match tag {
            "light" => Some(Self::Light),
            "dark" => Some(Self::Dark),
            _ => None,
        }
    }

    /// Canonical persisted tag.
    pub fn as_tag(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }
}

/// Resolved user preferences, always populated with defaults when unavailable.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Preferences {
    /// Selected language.
    pub language: Language,
    /// Selected theme.
    pub theme: Theme,
}

/// Store bound to one application's `preferences.json`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreferencesStore {
    path: PathBuf,
}

impl PreferencesStore {
    /// Creates a store rooted at `data_dir` (`<data_dir>/preferences.json`).
    pub fn new(data_dir: impl AsRef<Path>) -> Self {
        Self {
            path: data_dir.as_ref().join(FILE_NAME),
        }
    }

    /// Path of the preference file.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Loads preferences. Every I/O, parse or schema error falls back to
    /// defaults so startup can proceed. Unknown field values fall back
    /// individually to their documented default.
    pub fn load(&self) -> Preferences {
        let Ok(raw) = fs::read_to_string(&self.path) else {
            return Preferences::default();
        };
        parse_preferences(&raw)
    }

    /// Persists preferences atomically through a same-directory temporary file.
    pub fn save(&self, preferences: Preferences) -> Result<(), String> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)
                .map_err(|error| format!("create preferences directory: {error}"))?;
        }
        let serialized = json!({
            "schema_version": SCHEMA_VERSION,
            "language": preferences.language.as_tag(),
            "theme": preferences.theme.as_tag(),
        })
        .to_string();
        let file_name = self
            .path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or(FILE_NAME);
        let temporary_name = format!(".{file_name}.onyx-{}.tmp", uuid::Uuid::new_v4());
        let temporary = self.path.with_file_name(temporary_name);
        let write_result = (|| -> Result<(), String> {
            let mut file = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&temporary)
                .map_err(|error| format!("create temporary preferences file: {error}"))?;
            file.write_all(serialized.as_bytes())
                .map_err(|error| format!("write temporary preferences file: {error}"))?;
            file.sync_all()
                .map_err(|error| format!("sync temporary preferences file: {error}"))?;
            Ok(())
        })();
        if let Err(error) = write_result {
            let _ = fs::remove_file(&temporary);
            return Err(error);
        }
        // std::fs::rename replaces on Unix. Windows may reject replacing an
        // existing destination, so remove first only on that failure path.
        if let Err(first_error) = fs::rename(&temporary, &self.path) {
            if self.path.exists() {
                if let Err(second_error) = fs::remove_file(&self.path) {
                    let _ = fs::remove_file(&temporary);
                    return Err(format!(
                        "replace preferences file: {first_error}; remove old file: {second_error}"
                    ));
                }
                if let Err(error) = fs::rename(&temporary, &self.path) {
                    let _ = fs::remove_file(&temporary);
                    return Err(format!("replace preferences file: {error}"));
                }
            } else {
                let _ = fs::remove_file(&temporary);
                return Err(format!("replace preferences file: {first_error}"));
            }
        }
        Ok(())
    }
}

/// Parses a preference document. Exposed for deterministic unit tests.
pub fn parse_preferences(raw: &str) -> Preferences {
    let Ok(value) = serde_json::from_str::<Value>(raw) else {
        return Preferences::default();
    };
    let Some(object) = value.as_object() else {
        return Preferences::default();
    };
    if object.get("schema_version").and_then(Value::as_u64) != Some(SCHEMA_VERSION) {
        return Preferences::default();
    }
    Preferences {
        language: object
            .get("language")
            .and_then(Value::as_str)
            .and_then(Language::from_tag)
            .unwrap_or_default(),
        theme: object
            .get("theme")
            .and_then(Value::as_str)
            .and_then(Theme::from_tag)
            .unwrap_or_default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch_dir() -> PathBuf {
        let dir = std::env::temp_dir().join(format!("onyx-prefs-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).expect("scratch directory");
        dir
    }

    #[test]
    fn missing_file_uses_defaults() {
        let dir = scratch_dir();
        let store = PreferencesStore::new(&dir);
        assert_eq!(store.load(), Preferences::default());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn corrupt_or_unreadable_file_uses_defaults() {
        let dir = scratch_dir();
        let store = PreferencesStore::new(&dir);
        fs::write(store.path(), b"{not valid json").unwrap();
        assert_eq!(store.load(), Preferences::default());
        // A directory at the file path is unreadable as a file.
        fs::remove_file(store.path()).unwrap();
        fs::create_dir(store.path()).unwrap();
        assert_eq!(store.load(), Preferences::default());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn unknown_values_and_versions_use_documented_defaults() {
        assert_eq!(
            parse_preferences(r#"{"schema_version":1,"language":"fa","theme":"dark"}"#),
            Preferences {
                language: Language::Fa,
                theme: Theme::Dark,
            }
        );
        assert_eq!(
            parse_preferences(r#"{"schema_version":1,"language":"xx","theme":"neon"}"#),
            Preferences::default()
        );
        assert_eq!(
            parse_preferences(r#"{"schema_version":2,"language":"fa","theme":"dark"}"#),
            Preferences::default()
        );
        assert_eq!(
            parse_preferences(r#"{"schema_version":1,"language":5,"theme":null}"#),
            Preferences::default()
        );
        assert_eq!(parse_preferences(r#""en""#), Preferences::default());
    }

    #[test]
    fn save_and_reload_round_trip_schema_v1_fields() {
        let dir = scratch_dir();
        let store = PreferencesStore::new(&dir);
        let saved = Preferences {
            language: Language::Fa,
            theme: Theme::Dark,
        };
        store.save(saved).expect("save preferences");
        let raw = fs::read_to_string(store.path()).unwrap();
        let expected = r#"{"language":"fa","schema_version":1,"theme":"dark"}"#;
        assert_eq!(raw, expected);
        assert_eq!(store.load(), saved);
        store
            .save(Preferences::default())
            .expect("replace preferences");
        assert_eq!(store.load(), Preferences::default());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn language_direction_metadata_is_complete() {
        assert_eq!(Language::En.as_tag(), "en");
        assert_eq!(Language::Fa.as_tag(), "fa");
        assert!(!Language::En.is_rtl());
        assert!(Language::Fa.is_rtl());
        assert_eq!(Theme::Light.as_tag(), "light");
        assert_eq!(Theme::Dark.as_tag(), "dark");
    }
}
