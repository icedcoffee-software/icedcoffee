//! Line-based IPC commands from the shell socket.

use thiserror::Error;

/// Parsed IPC request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IpcCommand {
    /// Reload configuration.
    Reload,
    /// Exit the shell.
    Quit,
    /// Toggle the launcher overlay.
    ToggleLauncher,
    /// Toggle the on-screen keyboard.
    ToggleKeyboard,
    /// Toggle the dock.
    ToggleDock,
    /// Open the theme editor.
    ShowEditor,
    /// Push a notification with app, summary, and body.
    Notify {
        app: String,
        summary: String,
        body: String,
    },
}

/// IPC parse failure.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum IpcError {
    /// Line too long or malformed.
    #[error("invalid ipc line")]
    InvalidLine,
    /// Unknown or forbidden opcode.
    #[error("unknown opcode")]
    UnknownOpcode,
    /// Notify fields missing.
    #[error("invalid notify fields")]
    InvalidNotify,
}

const MAX_LINE: usize = 8192;

/// Parses one IPC line without trailing newline.
pub fn parse_ipc(line: &str) -> Result<IpcCommand, IpcError> {
    let trimmed = line.strip_suffix('\n').unwrap_or(line);
    if trimmed.len() > MAX_LINE {
        return Err(IpcError::InvalidLine);
    }
    let trimmed = trimmed.trim_end_matches('\r');
    if trimmed.is_empty() {
        return Err(IpcError::InvalidLine);
    }
    if let Some(rest) = trimmed.strip_prefix("notify\t") {
        let parts: Vec<&str> = rest.splitn(3, '\t').collect();
        if parts.len() != 3 {
            return Err(IpcError::InvalidNotify);
        }
        let app = parts[0];
        let summary = parts[1];
        let body = parts[2];
        if app.is_empty() || summary.is_empty() {
            return Err(IpcError::InvalidNotify);
        }
        return Ok(IpcCommand::Notify {
            app: app.to_string(),
            summary: summary.to_string(),
            body: body.to_string(),
        });
    }
    match trimmed {
        "reload" => Ok(IpcCommand::Reload),
        "quit" => Ok(IpcCommand::Quit),
        "toggle-launcher" => Ok(IpcCommand::ToggleLauncher),
        "toggle-keyboard" => Ok(IpcCommand::ToggleKeyboard),
        "toggle-dock" => Ok(IpcCommand::ToggleDock),
        "show-editor" => Ok(IpcCommand::ShowEditor),
        "inject" | "type" | "exec" => Err(IpcError::UnknownOpcode),
        _ => Err(IpcError::UnknownOpcode),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_reload() {
        assert_eq!(parse_ipc("reload").unwrap(), IpcCommand::Reload);
    }

    #[test]
    fn parse_notify() {
        let c = parse_ipc("notify\tapp\tsummary\tbody").unwrap();
        assert!(matches!(c, IpcCommand::Notify { .. }));
    }

    #[test]
    fn reject_inject() {
        assert_eq!(parse_ipc("inject"), Err(IpcError::UnknownOpcode));
        assert_eq!(parse_ipc("type"), Err(IpcError::UnknownOpcode));
        assert_eq!(parse_ipc("exec"), Err(IpcError::UnknownOpcode));
    }

    #[test]
    fn reject_empty_notify_fields() {
        assert_eq!(
            parse_ipc("notify\t\tsummary\tbody"),
            Err(IpcError::InvalidNotify)
        );
    }
}
