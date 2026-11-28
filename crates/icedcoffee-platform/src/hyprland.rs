//! Hyprland `hyprctl` JSON output parsers.

use serde_json::Value;
use thiserror::Error;

/// Maximum accepted JSON payload size in bytes.
pub const MAX_JSON_BYTES: usize = 1_048_576;

/// Error while parsing Hyprland JSON.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ParseError {
    /// Input exceeded the size limit.
    #[error("input exceeds maximum size")]
    TooLarge,
    /// JSON syntax or type mismatch.
    #[error("invalid json")]
    InvalidJson,
}

fn check_size(json: &str) -> Result<(), ParseError> {
    if json.len() > MAX_JSON_BYTES {
        return Err(ParseError::TooLarge);
    }
    Ok(())
}

/// One workspace entry from `hyprctl workspaces -j`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceInfo {
    /// Workspace id.
    pub id: i32,
    /// Workspace name.
    pub name: String,
    /// Window count on the workspace.
    pub windows: u32,
    /// Monitor name.
    pub monitor: String,
    /// Whether this workspace is active.
    pub active: bool,
}

fn workspace_from_value(v: &Value) -> Option<WorkspaceInfo> {
    let id = v.get("id")?.as_i64()? as i32;
    let name = v
        .get("name")
        .and_then(|n| n.as_str())
        .map(str::to_owned)
        .unwrap_or_else(|| id.to_string());
    let windows = v.get("windows").and_then(|w| w.as_u64()).unwrap_or(0) as u32;
    let monitor = v
        .get("monitor")
        .and_then(|m| m.as_str())
        .unwrap_or("")
        .to_owned();
    Some(WorkspaceInfo {
        id,
        name,
        windows,
        monitor,
        active: false,
    })
}

/// Parses the JSON array from `hyprctl workspaces -j`.
pub fn parse_workspaces(json: &str) -> Result<Vec<WorkspaceInfo>, ParseError> {
    check_size(json)?;
    let value: Value = serde_json::from_str(json).map_err(|_| ParseError::InvalidJson)?;
    let array = value.as_array().ok_or(ParseError::InvalidJson)?;
    let mut out = Vec::with_capacity(array.len());
    for item in array {
        let ws = workspace_from_value(item).ok_or(ParseError::InvalidJson)?;
        out.push(ws);
    }
    Ok(out)
}

/// Parses active workspace id from `hyprctl activeworkspace -j`.
pub fn parse_active_workspace(json: &str) -> Result<i32, ParseError> {
    check_size(json)?;
    let value: Value = serde_json::from_str(json).map_err(|_| ParseError::InvalidJson)?;
    value
        .get("id")
        .and_then(|id| id.as_i64())
        .map(|id| id as i32)
        .ok_or(ParseError::InvalidJson)
}

/// Parses window title from `hyprctl activewindow -j`.
pub fn parse_active_window(json: &str) -> Result<String, ParseError> {
    check_size(json)?;
    let value: Value = serde_json::from_str(json).map_err(|_| ParseError::InvalidJson)?;
    Ok(value
        .get("title")
        .and_then(|t| t.as_str())
        .unwrap_or("")
        .to_owned())
}

/// Marks exactly one workspace as active by id.
pub fn mark_active(workspaces: &mut [WorkspaceInfo], active_id: i32) {
    for ws in workspaces.iter_mut() {
        ws.active = ws.id == active_id;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WORKSPACES_JSON: &str = r#"[
        {"id": 1, "name": "main", "windows": 2, "monitor": "DP-1"},
        {"id": 2, "windows": 0, "monitor": "DP-1"}
    ]"#;

    #[test]
    fn parse_workspaces_fixture() {
        let list = parse_workspaces(WORKSPACES_JSON).expect("valid");
        assert_eq!(list.len(), 2);
        assert_eq!(
            list[0],
            WorkspaceInfo {
                id: 1,
                name: "main".to_owned(),
                windows: 2,
                monitor: "DP-1".to_owned(),
                active: false,
            }
        );
        assert_eq!(list[1].name, "2");
    }

    #[test]
    fn parse_active_workspace_id() {
        let json = r#"{"id": 3, "name": "ws"}"#;
        assert_eq!(parse_active_workspace(json), Ok(3));
    }

    #[test]
    fn parse_active_window_title() {
        let json = r#"{"title": "Terminal"}"#;
        assert_eq!(parse_active_window(json), Ok("Terminal".to_owned()));
        assert_eq!(parse_active_window(r#"{}"#), Ok(String::new()));
    }

    #[test]
    fn invalid_json_errors() {
        assert_eq!(parse_workspaces("not json"), Err(ParseError::InvalidJson));
    }

    #[test]
    fn mark_active_one() {
        let mut list = parse_workspaces(WORKSPACES_JSON).expect("valid");
        mark_active(&mut list, 2);
        assert!(!list[0].active);
        assert!(list[1].active);
    }
}
