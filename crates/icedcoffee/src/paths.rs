//! XDG and home directory helpers.

use std::path::{Path, PathBuf};

/// Returns the user home directory.
pub fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/"))
}

/// Returns `XDG_CONFIG_HOME` or home `.config`.
pub fn config_home() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home_dir().join(".config"))
}

/// Returns `XDG_RUNTIME_DIR` when set.
pub fn runtime_dir() -> Option<PathBuf> {
    std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from)
}

/// Returns `XDG_DATA_HOME` or home `.local/share`.
pub fn data_home() -> PathBuf {
    std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home_dir().join(".local/share"))
}

/// Application search paths from XDG data dirs.
pub fn application_dirs() -> Vec<PathBuf> {
    let mut out = vec![data_home().join("applications")];
    if let Ok(dirs) = std::env::var("XDG_DATA_DIRS") {
        for part in dirs.split(':').filter(|s| !s.is_empty()) {
            out.push(Path::new(part).join("applications"));
        }
    }
    out.push(PathBuf::from("/usr/share/applications"));
    out
}
