#[cfg(test)]
mod unit {
    use icedcoffee_core::{Config, DEFAULT_TOML, parse_ipc};

    use crate::ipc_notify::{NotifyFormatError, format_notify_line};
    use crate::spawn::{SpawnError, validate_spawn_argv};

    #[test]
    fn default_config_parses() {
        let cfg = Config::parse(DEFAULT_TOML);
        assert!(cfg.is_ok());
    }

    #[test]
    fn notify_ipc_line_format() {
        let line = format_notify_line("app", "summary", "body").expect("format");
        assert_eq!(line, "notify\tapp\tsummary\tbody");
        let cmd = parse_ipc(&line).expect("parse");
        assert!(matches!(cmd, icedcoffee_core::IpcCommand::Notify { .. }));
    }

    #[test]
    fn notify_rejects_tabs_in_fields() {
        assert_eq!(
            format_notify_line("a\tb", "summary", "body"),
            Err(NotifyFormatError::InvalidField)
        );
    }

    #[test]
    fn spawn_rejects_bash() {
        assert_eq!(
            validate_spawn_argv(&["bash".into(), "-c".into(), "id".into()]),
            Err(SpawnError::Shell)
        );
    }

    #[test]
    fn spawn_rejects_env_bash() {
        assert_eq!(
            validate_spawn_argv(&["env".into(), "bash".into(), "-c".into(), "id".into(),]),
            Err(SpawnError::Shell)
        );
    }

    #[test]
    fn spawn_accepts_echo() {
        assert!(validate_spawn_argv(&["echo".into(), "hi".into()]).is_ok());
    }

    #[test]
    fn notice_row_hits_second_card() {
        assert_eq!(crate::ui::notice_row(40, 34, 72, 3), Some(0));
        assert_eq!(crate::ui::notice_row(110, 34, 72, 3), Some(1));
        assert!(crate::ui::notice_row(10, 34, 72, 3).is_none());
    }
}
