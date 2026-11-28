//! Load and save configuration and themes.

use std::fs;
use std::path::{Path, PathBuf};

use icedcoffee_core::{
    Config, ConfigError, Theme, ThemeDraft, config_path, confined_join, theme_for,
};

use crate::paths::{config_home, home_dir};

const MAX_CONFIG_BYTES: usize = 256 * 1024;

/// Resolved config file path for reads and writes.
pub fn resolve_config_path(explicit: Option<&Path>) -> PathBuf {
    explicit
        .map(Path::to_path_buf)
        .unwrap_or_else(|| config_path(Some(&config_home()), &home_dir()))
}

/// Loads config from disk or returns default when missing.
pub fn load_config(path: &Path) -> Config {
    let Ok(bytes) = fs::read(path) else {
        return Config::default();
    };
    if bytes.len() > MAX_CONFIG_BYTES {
        return Config::default();
    };
    let Ok(text) = String::from_utf8(bytes) else {
        return Config::default();
    };
    Config::load(&text, text.len()).unwrap_or_default()
}

/// Parses config text for the check subcommand.
pub fn check_config_text(text: &str) -> Result<(), ConfigError> {
    Config::load(text, text.len())?;
    Ok(())
}

/// Loads config text from a path for the check subcommand.
pub fn check_config_path(path: &Path) -> Result<(), ConfigError> {
    let bytes = fs::read(path).map_err(|_| ConfigError::TomlParse)?;
    if bytes.len() > MAX_CONFIG_BYTES {
        return Err(ConfigError::TooLarge);
    }
    let text = String::from_utf8(bytes).map_err(|_| ConfigError::TomlParse)?;
    check_config_text(&text)
}

fn theme_file_candidates(name: &str) -> Vec<PathBuf> {
    let mut v = Vec::new();
    v.push(
        home_dir()
            .join(".config/icedcoffee/themes")
            .join(format!("{name}.toml")),
    );
    v.push(
        config_home()
            .join("icedcoffee/themes")
            .join(format!("{name}.toml")),
    );
    v
}

/// Resolves the active theme for a config.
pub fn load_theme(cfg: &Config) -> Theme {
    let name = &cfg.theme.name;
    for path in theme_file_candidates(name) {
        if let Ok(text) = fs::read_to_string(&path) {
            if let Ok(draft) = ThemeDraft::from_toml(&text) {
                return draft.theme().clone();
            }
        }
    }
    theme_for(cfg)
}

/// Writes config atomically under the config directory.
pub fn write_config(cfg: &Config, path: &Path) -> std::io::Result<()> {
    let parent = path
        .parent()
        .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "no parent"))?;
    fs::create_dir_all(parent)?;
    let tmp = path.with_extension("toml.tmp");
    fs::write(&tmp, cfg.to_toml())?;
    fs::rename(tmp, path)
}

/// Saves a theme draft to `themes/<name>.toml` under the config directory.
pub fn save_theme(
    draft: &ThemeDraft,
    config_file: &Path,
) -> Result<(), icedcoffee_core::EditorError> {
    let root = config_file
        .parent()
        .ok_or(icedcoffee_core::EditorError::InvalidName)?;
    let rel = Path::new("themes").join(format!("{}.toml", draft.theme().name));
    let path = confined_join(root, &rel).map_err(|_| icedcoffee_core::EditorError::InvalidName)?;
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let tmp = path.with_extension("toml.tmp");
    fs::write(&tmp, draft.to_toml()).map_err(|_| icedcoffee_core::EditorError::InvalidName)?;
    fs::rename(&tmp, &path).map_err(|_| icedcoffee_core::EditorError::InvalidName)?;
    Ok(())
}
