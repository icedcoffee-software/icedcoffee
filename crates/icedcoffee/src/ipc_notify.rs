//! Notify IPC line formatting.

use thiserror::Error;

/// Notify field validation failure.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum NotifyFormatError {
    /// A field contains a tab or newline.
    #[error("invalid notify field")]
    InvalidField,
}

fn valid_field(s: &str) -> bool {
    !s.is_empty() && !s.bytes().any(|b| b == b'\t' || b == b'\n' || b == b'\r')
}

/// Builds the `notify` IPC line with tab separators.
pub fn format_notify_line(
    app: &str,
    summary: &str,
    body: &str,
) -> Result<String, NotifyFormatError> {
    if !valid_field(app) || !valid_field(summary) || !valid_field(body) {
        return Err(NotifyFormatError::InvalidField);
    }
    Ok(format!("notify\t{app}\t{summary}\t{body}"))
}
