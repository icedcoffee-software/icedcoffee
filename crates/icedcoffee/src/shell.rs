//! Main bar shell entry.

mod app;

use std::path::Path;

use crate::config_io::{load_config, load_theme, resolve_config_path};
use crate::dbus_notify::SharedInbox;
use crate::ipc_server::IpcMailbox;
use crate::paths::runtime_dir;

/// Starts the graphical shell.
pub fn run(config_arg: Option<&Path>) -> iced::Result {
    let config_path = resolve_config_path(config_arg);
    let config = load_config(&config_path);
    let theme = load_theme(&config);
    let mailbox = IpcMailbox::new();
    let _ = mailbox.spawn_listener(runtime_dir().as_deref());
    let inbox: SharedInbox = std::sync::Arc::new(std::sync::Mutex::new(
        icedcoffee_core::Inbox::new(config.notifications.history),
    ));
    if config.notifications.enabled {
        crate::dbus_notify::spawn_notification_service(
            std::sync::Arc::clone(&inbox),
            u64::from(config.notifications.timeout_ms),
        );
    }
    let session = icedcoffee_platform::detect(
        std::env::var("WAYLAND_DISPLAY").ok().as_deref(),
        std::env::var("DISPLAY").ok().as_deref(),
    );
    let _ = session;
    app::run_x11(config, config_path, theme, mailbox, inbox)
}
