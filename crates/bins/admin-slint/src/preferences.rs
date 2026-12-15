//! Admin Slint local preference location (Q-14).
//!
//! Preferences are non-secret and live in the per-application OS data folder,
//! separate from authentication state and the keyring.

use std::path::PathBuf;

use client_composition::preferences::PreferencesStore;

/// Resolves `onyx-admin/preferences.json` in the platform application-data
/// directory.
pub fn data_dir() -> Result<PathBuf, String> {
    let base = if cfg!(target_os = "windows") {
        std::env::var_os("APPDATA").map(PathBuf::from)
    } else if cfg!(target_os = "macos") {
        std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Library/Application Support"))
    } else {
        std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
    };
    base.map(|base| base.join("onyx-admin"))
        .ok_or_else(|| "no per-user data folder is available".to_string())
}

/// Builds the preference store when a data directory is available.
pub fn store() -> Option<PreferencesStore> {
    data_dir().ok().map(PreferencesStore::new)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preference_file_is_named_separately_from_desktop() {
        let dir = data_dir().unwrap_or_else(|_| PathBuf::from("fallback"));
        let store = PreferencesStore::new(dir);
        assert!(store.path().ends_with("preferences.json"));
        assert!(store.path().to_string_lossy().contains("onyx-admin"));
    }
}
