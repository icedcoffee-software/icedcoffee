//! Bar item model from config and live readings.

use std::collections::BTreeMap;

use crate::clock::{ClockError, format_clock};
use crate::config::Config;
use crate::sample::Memory;

/// Live values collected by the shell.
#[derive(Debug, Clone, PartialEq)]
pub struct Readings {
    pub now_unix: i64,
    pub offset_min: i32,
    pub cpu: Option<f64>,
    pub mem: Option<Memory>,
    pub bat: Option<crate::sample::Battery>,
    pub net: Option<crate::sample::NetRate>,
    pub title: String,
    pub workspaces: Vec<Workspace>,
    pub commands: BTreeMap<String, String>,
    pub notification_count: u32,
}

/// One workspace button.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Workspace {
    pub id: u32,
    pub name: String,
    pub active: bool,
    pub occupied: bool,
}

/// Bar module kind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ItemKind {
    /// Launcher button.
    Launcher,
    /// Workspace button.
    Workspace { id: u32 },
    /// Window title.
    Title,
    /// Clock label.
    Clock,
    /// Network throughput.
    Network,
    /// CPU use.
    Cpu,
    /// Memory use.
    Memory,
    /// Battery percent.
    Battery,
    /// Keyboard toggle.
    Keyboard,
    /// Notification count.
    Notifications,
    /// Power menu.
    Power,
    /// Empty spacer.
    Spacer,
    /// Static text from config.
    Text,
    /// Periodic command output.
    Command { name: String },
}

/// One rendered bar cell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub kind: ItemKind,
    pub label: String,
    pub active: bool,
    pub urgent: bool,
}

/// Left, center, and right bar contents.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BarModel {
    pub left: Vec<Item>,
    pub center: Vec<Item>,
    pub right: Vec<Item>,
}

fn parse_token(token: &str) -> Result<ItemKind, ClockError> {
    match token {
        "launcher" => Ok(ItemKind::Launcher),
        "workspaces" => Ok(ItemKind::Workspace { id: 0 }),
        "title" => Ok(ItemKind::Title),
        "clock" => Ok(ItemKind::Clock),
        "network" => Ok(ItemKind::Network),
        "cpu" => Ok(ItemKind::Cpu),
        "memory" => Ok(ItemKind::Memory),
        "battery" => Ok(ItemKind::Battery),
        "keyboard" => Ok(ItemKind::Keyboard),
        "notifications" => Ok(ItemKind::Notifications),
        "power" => Ok(ItemKind::Power),
        "spacer" => Ok(ItemKind::Spacer),
        other => {
            if other.strip_prefix("text:").is_some() {
                Ok(ItemKind::Text)
            } else if let Some(name) = other.strip_prefix("cmd:") {
                Ok(ItemKind::Command {
                    name: name.to_string(),
                })
            } else {
                Err(ClockError::InvalidToken)
            }
        }
    }
}

fn label_for(
    kind: &ItemKind,
    token: &str,
    readings: &Readings,
    config: &Config,
) -> Result<String, ClockError> {
    match kind {
        ItemKind::Launcher => Ok("Apps".into()),
        ItemKind::Workspace { .. } => Ok(String::new()),
        ItemKind::Title => Ok(readings.title.clone()),
        ItemKind::Clock => {
            format_clock(&config.clock.format, readings.now_unix, readings.offset_min)
        }
        ItemKind::Network => Ok(readings
            .net
            .map(|n| crate::sample::net_label(&n))
            .unwrap_or_else(|| "...".into())),
        ItemKind::Cpu => Ok(readings
            .cpu
            .map(crate::sample::cpu_label)
            .unwrap_or_else(|| "...".into())),
        ItemKind::Memory => Ok(readings
            .mem
            .map(|m| crate::sample::mem_label(crate::sample::mem_percent(&m)))
            .unwrap_or_else(|| "...".into())),
        ItemKind::Battery => {
            if let Some(b) = readings.bat {
                Ok(crate::sample::bat_label(&b))
            } else {
                Ok("...".into())
            }
        }
        ItemKind::Keyboard => Ok("Keys".into()),
        ItemKind::Notifications => Ok(readings.notification_count.to_string()),
        ItemKind::Power => Ok("Power".into()),
        ItemKind::Spacer => Ok(String::new()),
        ItemKind::Text => Ok(token.strip_prefix("text:").unwrap_or("").to_string()),
        ItemKind::Command { name } => Ok(readings
            .commands
            .get(name)
            .cloned()
            .unwrap_or_else(|| "...".into())),
    }
}

fn urgent_for(kind: &ItemKind, readings: &Readings) -> bool {
    match kind {
        ItemKind::Battery => readings
            .bat
            .is_some_and(|b| b.percent <= 15 && !b.charging && !b.full),
        _ => false,
    }
}

fn expand_modules(
    tokens: &[String],
    readings: &Readings,
    config: &Config,
) -> Result<Vec<Item>, ClockError> {
    let mut items = Vec::new();
    for token in tokens {
        let kind = parse_token(token)?;
        if matches!(kind, ItemKind::Title) && readings.title.is_empty() {
            continue;
        }
        if matches!(kind, ItemKind::Workspace { .. }) {
            if readings.workspaces.is_empty() {
                items.push(Item {
                    kind: ItemKind::Workspace { id: 1 },
                    label: "1".into(),
                    active: true,
                    urgent: false,
                });
            } else {
                for ws in &readings.workspaces {
                    items.push(Item {
                        kind: ItemKind::Workspace { id: ws.id },
                        label: ws.name.clone(),
                        active: ws.active,
                        urgent: false,
                    });
                }
            }
            continue;
        }
        let label = label_for(&kind, token, readings, config)?;
        let urgent = urgent_for(&kind, readings);
        items.push(Item {
            kind,
            label,
            active: false,
            urgent,
        });
    }
    Ok(items)
}

/// Builds bar items from config and readings.
pub fn render_bar(config: &Config, readings: &Readings) -> Result<BarModel, ClockError> {
    Ok(BarModel {
        left: expand_modules(&config.modules.left, readings, config)?,
        center: expand_modules(&config.modules.center, readings, config)?,
        right: expand_modules(&config.modules.right, readings, config)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    #[test]
    fn default_bar_renders() {
        let cfg = Config::default();
        let readings = Readings {
            now_unix: 0,
            offset_min: 0,
            cpu: None,
            mem: None,
            bat: None,
            net: None,
            title: String::new(),
            workspaces: vec![],
            commands: BTreeMap::new(),
            notification_count: 2,
        };
        let model = render_bar(&cfg, &readings).unwrap();
        assert!(!model.left.is_empty());
    }
}
