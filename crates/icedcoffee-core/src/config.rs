//! TOML configuration parsing and validation.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::command::{CommandSpec, validate_command};
use crate::theme::builtin;

const MAX_CONFIG_BYTES: usize = 256 * 1024;

/// Screen edge placement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Edge {
    /// Top edge.
    #[default]
    Top,
    /// Bottom edge.
    Bottom,
    /// Left edge.
    Left,
    /// Right edge.
    Right,
}

/// Touch input mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TouchMode {
    /// Enable when a touch device is seen.
    #[default]
    Auto,
    /// Force touch UI on.
    On,
    /// Force touch UI off.
    Off,
}

/// On-screen keyboard visibility mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum KeyboardMode {
    /// Show when touch and a field is focused.
    #[default]
    Auto,
    /// Show whenever a field is focused.
    Always,
    /// Never show unless toggled.
    Never,
}

/// Keyboard layout name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum KeyboardLayout {
    /// QWERTY layout.
    #[default]
    Qwerty,
    /// AZERTY layout.
    Azerty,
    /// Dvorak layout.
    Dvorak,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct BarSection {
    pub edge: Edge,
    pub thickness: u16,
    pub margin: u16,
    pub exclusive: bool,
    pub auto_hide: bool,
    pub auto_hide_ms: u16,
    pub peek: u8,
}

impl Default for BarSection {
    fn default() -> Self {
        Self {
            edge: Edge::Top,
            thickness: 34,
            margin: 6,
            exclusive: true,
            auto_hide: false,
            auto_hide_ms: 400,
            peek: 3,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct DockSection {
    pub enabled: bool,
    pub edge: Edge,
    pub icon: u16,
    pub pinned: Vec<String>,
}

impl Default for DockSection {
    fn default() -> Self {
        Self {
            enabled: false,
            edge: Edge::Bottom,
            icon: 56,
            pinned: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct LauncherSection {
    pub enabled: bool,
    pub max_results: u8,
    pub terminal: Vec<String>,
    pub prompt: String,
}

impl Default for LauncherSection {
    fn default() -> Self {
        Self {
            enabled: true,
            max_results: 8,
            terminal: Vec::new(),
            prompt: "Search".into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct NotificationsSection {
    pub enabled: bool,
    pub width: u16,
    pub timeout_ms: u32,
    pub max_visible: u8,
    pub history: u16,
    pub gap: u8,
}

impl Default for NotificationsSection {
    fn default() -> Self {
        Self {
            enabled: true,
            width: 380,
            timeout_ms: 5000,
            max_visible: 4,
            history: 50,
            gap: 8,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct InputSection {
    pub touch: TouchMode,
    pub min_target: u16,
    pub long_press_ms: u16,
    pub swipe_px: u16,
    pub double_tap_ms: u16,
    pub slop_px: u8,
}

impl Default for InputSection {
    fn default() -> Self {
        Self {
            touch: TouchMode::Auto,
            min_target: 44,
            long_press_ms: 450,
            swipe_px: 48,
            double_tap_ms: 280,
            slop_px: 8,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct KeyboardSection {
    pub enabled: bool,
    pub mode: KeyboardMode,
    pub layout: KeyboardLayout,
    pub system: bool,
    pub height: u16,
}

impl Default for KeyboardSection {
    fn default() -> Self {
        Self {
            enabled: true,
            mode: KeyboardMode::Auto,
            layout: KeyboardLayout::Qwerty,
            system: false,
            height: 280,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ThemeSection {
    pub name: String,
}

impl Default for ThemeSection {
    fn default() -> Self {
        Self {
            name: "windows".into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ModulesSection {
    pub left: Vec<String>,
    pub center: Vec<String>,
    pub right: Vec<String>,
}

impl Default for ModulesSection {
    fn default() -> Self {
        Self {
            left: vec!["launcher".into(), "workspaces".into(), "title".into()],
            center: vec!["clock".into()],
            right: vec![
                "network".into(),
                "cpu".into(),
                "memory".into(),
                "battery".into(),
                "keyboard".into(),
                "notifications".into(),
                "power".into(),
            ],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ClockSection {
    pub format: String,
}

impl Default for ClockSection {
    fn default() -> Self {
        Self {
            format: "%H:%M".into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CommandEntry {
    pub name: String,
    pub argv: Vec<String>,
    pub interval_ms: u64,
    pub timeout_ms: u64,
}

/// Full icedcoffee configuration.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub bar: BarSection,
    pub dock: DockSection,
    pub launcher: LauncherSection,
    pub notifications: NotificationsSection,
    #[serde(rename = "input")]
    pub input: InputSection,
    pub keyboard: KeyboardSection,
    pub theme: ThemeSection,
    pub modules: ModulesSection,
    pub clock: ClockSection,
    #[serde(default)]
    pub command: Vec<CommandEntry>,
}

/// Embedded default configuration text.
pub const DEFAULT_TOML: &str = r#"[bar]
edge = "top"
thickness = 34
margin = 6
exclusive = true
auto_hide = false
auto_hide_ms = 400
peek = 3

[dock]
enabled = false
edge = "bottom"
icon = 56
pinned = []

[launcher]
enabled = true
max_results = 8
terminal = []
prompt = "Search"

[notifications]
enabled = true
width = 380
timeout_ms = 5000
max_visible = 4
history = 50
gap = 8

[input]
touch = "auto"
min_target = 44
long_press_ms = 450
swipe_px = 48
double_tap_ms = 280
slop_px = 8

[keyboard]
enabled = true
mode = "auto"
layout = "qwerty"
system = false
height = 280

[theme]
name = "windows"

[modules]
left = ["launcher", "workspaces", "title"]
center = ["clock"]
right = ["network", "cpu", "memory", "battery", "keyboard", "notifications", "power"]

[clock]
format = "%H:%M"
"#;

/// Config parse or validation error.
#[derive(Debug, Error, PartialEq)]
pub enum ConfigError {
    /// File exceeds size limit.
    #[error("config too large")]
    TooLarge,
    /// TOML syntax error.
    #[error("toml parse error")]
    TomlParse,
    /// Field out of range or invalid token.
    #[error("invalid config: {0}")]
    Invalid(String),
}

fn valid_theme_name(name: &str) -> bool {
    if builtin(name).is_some() {
        return true;
    }
    if name.is_empty() || name.len() > 32 {
        return false;
    }
    name.bytes()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

fn validate_module_token(token: &str, commands: &HashSet<String>) -> Result<(), String> {
    const SIMPLE: &[&str] = &[
        "launcher",
        "workspaces",
        "title",
        "clock",
        "network",
        "cpu",
        "memory",
        "battery",
        "keyboard",
        "notifications",
        "power",
        "spacer",
    ];
    if SIMPLE.contains(&token) {
        return Ok(());
    }
    if let Some(val) = token.strip_prefix("text:") {
        if val.is_empty() || val.len() > 64 || val.contains('\n') {
            return Err(format!("invalid text module: {token}"));
        }
        return Ok(());
    }
    if let Some(name) = token.strip_prefix("cmd:") {
        if name.is_empty() || !commands.contains(name) {
            return Err(format!("unknown command module: {token}"));
        }
        return Ok(());
    }
    Err(format!("unknown module token: {token}"))
}

fn validate_config(cfg: &Config) -> Result<Vec<CommandSpec>, ConfigError> {
    let b = &cfg.bar;
    if !(16..=128).contains(&b.thickness) {
        return Err(ConfigError::Invalid("bar.thickness".into()));
    }
    if b.margin > 64 {
        return Err(ConfigError::Invalid("bar.margin".into()));
    }
    if !(1..=8).contains(&b.peek) {
        return Err(ConfigError::Invalid("bar.peek".into()));
    }
    if b.auto_hide_ms > 10_000 {
        return Err(ConfigError::Invalid("bar.auto_hide_ms".into()));
    }
    if !(32..=128).contains(&cfg.dock.icon) {
        return Err(ConfigError::Invalid("dock.icon".into()));
    }
    if !(1..=50).contains(&cfg.launcher.max_results) {
        return Err(ConfigError::Invalid("launcher.max_results".into()));
    }
    if cfg.launcher.prompt.len() > 32 {
        return Err(ConfigError::Invalid("launcher.prompt".into()));
    }
    let n = &cfg.notifications;
    if !(200..=800).contains(&n.width) {
        return Err(ConfigError::Invalid("notifications.width".into()));
    }
    if n.timeout_ms > 120_000 {
        return Err(ConfigError::Invalid("notifications.timeout_ms".into()));
    }
    if !(1..=10).contains(&n.max_visible) {
        return Err(ConfigError::Invalid("notifications.max_visible".into()));
    }
    if !(1..=200).contains(&n.history) {
        return Err(ConfigError::Invalid("notifications.history".into()));
    }
    if n.gap > 32 {
        return Err(ConfigError::Invalid("notifications.gap".into()));
    }
    let i = &cfg.input;
    if !(32..=96).contains(&i.min_target) {
        return Err(ConfigError::Invalid("input.min_target".into()));
    }
    if !(150..=2000).contains(&i.long_press_ms) {
        return Err(ConfigError::Invalid("input.long_press_ms".into()));
    }
    if !(16..=200).contains(&i.swipe_px) {
        return Err(ConfigError::Invalid("input.swipe_px".into()));
    }
    if !(100..=800).contains(&i.double_tap_ms) {
        return Err(ConfigError::Invalid("input.double_tap_ms".into()));
    }
    if !(1..=32).contains(&i.slop_px) {
        return Err(ConfigError::Invalid("input.slop_px".into()));
    }
    if !(160..=480).contains(&cfg.keyboard.height) {
        return Err(ConfigError::Invalid("keyboard.height".into()));
    }
    if !valid_theme_name(&cfg.theme.name) {
        return Err(ConfigError::Invalid("theme.name".into()));
    }
    let mut specs = Vec::new();
    let mut names = HashSet::new();
    for entry in &cfg.command {
        let spec = validate_command(
            &entry.name,
            &entry.argv,
            entry.interval_ms,
            entry.timeout_ms,
        )
        .map_err(|e| ConfigError::Invalid(format!("command {}: {e}", entry.name)))?;
        if !names.insert(spec.name.clone()) {
            return Err(ConfigError::Invalid("duplicate command name".into()));
        }
        specs.push(spec);
    }
    let cmd_names: HashSet<String> = names;
    for list in [&cfg.modules.left, &cfg.modules.center, &cfg.modules.right] {
        for token in list {
            validate_module_token(token, &cmd_names).map_err(ConfigError::Invalid)?;
        }
    }
    Ok(specs)
}

impl Config {
    /// Parses configuration text.
    pub fn parse(text: &str) -> Result<Self, ConfigError> {
        Self::load(text, text.len())
    }

    /// Parses already-read text using an explicit byte length.
    pub fn load(text: &str, byte_len: usize) -> Result<Self, ConfigError> {
        if byte_len > MAX_CONFIG_BYTES {
            return Err(ConfigError::TooLarge);
        }
        let cfg: Config = toml::from_str(text).map_err(|_| ConfigError::TomlParse)?;
        validate_config(&cfg)?;
        Ok(cfg)
    }

    /// Serializes the configuration to TOML.
    pub fn to_toml(&self) -> String {
        toml::to_string_pretty(self).unwrap_or_default()
    }
}

/// Resolves the config file path from XDG or home.
pub fn config_path(xdg_config: Option<&Path>, home: &Path) -> PathBuf {
    let base = match xdg_config {
        Some(p) => p.to_path_buf(),
        None => home.join(".config"),
    };
    base.join("icedcoffee").join("config.toml")
}

/// Resolves the theme for rendering.
pub fn theme_for(config: &Config) -> crate::theme::Theme {
    if let Some(t) = builtin(&config.theme.name) {
        return t;
    }
    match builtin("windows") {
        Some(t) => t,
        None => crate::theme::Theme {
            name: "windows".into(),
            radius: 6,
            opacity: 0.96,
            glass: false,
            font_size: 13,
            bar: crate::theme::hx("#F3F3F3"),
            text: crate::theme::hx("#1A1A1A"),
            muted: crate::theme::hx("#5C5C5C"),
            accent: crate::theme::hx("#0067C0"),
            urgent: crate::theme::hx("#C42B1C"),
            border: crate::theme::hx("#D6D6D6"),
            hover: crate::theme::hx("#E8E8E8"),
            input: crate::theme::hx("#FFFFFF"),
            keyboard: crate::theme::hx("#F7F7F7"),
            key: crate::theme::hx("#FFFFFF"),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_round_trip() {
        let parsed = Config::parse(DEFAULT_TOML).unwrap();
        let def = Config::default();
        assert_eq!(parsed, def);
    }

    #[test]
    fn unknown_field_rejected() {
        let text = DEFAULT_TOML.to_string() + "\n[bar]\nunknown = true\n";
        assert!(Config::parse(&text).is_err());
    }

    #[test]
    fn too_large() {
        assert_eq!(
            Config::load("", MAX_CONFIG_BYTES + 1),
            Err(ConfigError::TooLarge)
        );
    }

    #[test]
    fn invalid_module_token() {
        let mut c = Config::default();
        c.modules.left = vec!["notreal".into()];
        let s = toml::to_string(&c).unwrap();
        assert!(Config::parse(&s).is_err());
    }

    #[test]
    fn config_path_home() {
        let p = config_path(None, Path::new("/home/user"));
        assert_eq!(
            p,
            PathBuf::from("/home/user/.config/icedcoffee/config.toml")
        );
    }
}
