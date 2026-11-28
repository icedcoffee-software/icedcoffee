//! Power menu actions.

/// Actions triggered from the bar power module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowerAction {
    /// Lock the session.
    Lock,
    /// Suspend the system.
    Suspend,
    /// Reboot the system.
    Reboot,
    /// Power off the system.
    Poweroff,
}

/// argv passed to the platform executor for each action.
pub fn power_argv(action: PowerAction) -> &'static [&'static str] {
    match action {
        PowerAction::Lock => &["loginctl", "lock-session"],
        PowerAction::Suspend => &["systemctl", "suspend"],
        PowerAction::Reboot => &["systemctl", "reboot"],
        PowerAction::Poweroff => &["systemctl", "poweroff"],
    }
}

/// Whether the UI should ask before running the action.
pub fn needs_confirm(action: PowerAction) -> bool {
    matches!(action, PowerAction::Reboot | PowerAction::Poweroff)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn confirm_reboot_only() {
        assert!(needs_confirm(PowerAction::Reboot));
        assert!(needs_confirm(PowerAction::Poweroff));
        assert!(!needs_confirm(PowerAction::Suspend));
    }

    #[test]
    fn lock_argv() {
        assert_eq!(power_argv(PowerAction::Lock)[0], "loginctl");
    }
}
