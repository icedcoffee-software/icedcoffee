//! Display session kind from environment variables.

/// Which graphical session is active according to environment variables.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionKind {
    /// Wayland session when `WAYLAND_DISPLAY` is set.
    Wayland,
    /// X11 session when `DISPLAY` is set and Wayland is not.
    X11,
    /// No session variables are set.
    None,
}

/// Detects the session kind from `WAYLAND_DISPLAY` and `DISPLAY`.
///
/// Non-empty `wayland_display` selects Wayland even if `display` is also set.
/// Otherwise a non-empty `display` selects X11. Empty strings count as unset.
pub fn detect(wayland_display: Option<&str>, display: Option<&str>) -> SessionKind {
    if wayland_display.is_some_and(|s| !s.is_empty()) {
        return SessionKind::Wayland;
    }
    if display.is_some_and(|s| !s.is_empty()) {
        return SessionKind::X11;
    }
    SessionKind::None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wayland_only() {
        assert_eq!(detect(Some("wayland-0"), None), SessionKind::Wayland);
    }

    #[test]
    fn wayland_wins_over_display() {
        assert_eq!(detect(Some("wayland-0"), Some(":0")), SessionKind::Wayland);
    }

    #[test]
    fn x11_only() {
        assert_eq!(detect(None, Some(":0")), SessionKind::X11);
    }

    #[test]
    fn none_when_unset_or_empty() {
        assert_eq!(detect(None, None), SessionKind::None);
        assert_eq!(detect(Some(""), Some("")), SessionKind::None);
        assert_eq!(detect(Some(""), Some(":0")), SessionKind::X11);
        assert_eq!(detect(Some("wl"), Some("")), SessionKind::Wayland);
    }
}
