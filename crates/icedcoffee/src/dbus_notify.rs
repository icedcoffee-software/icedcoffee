//! freedesktop notification D-Bus service.

use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use icedcoffee_core::{Inbox, Notice};
use zbus::connection::Builder;
use zbus::interface;

const MAX_MSG_BYTES: usize = 1024 * 1024;

/// Shared inbox for UI and D-Bus.
pub type SharedInbox = Arc<Mutex<Inbox>>;

struct Notifications {
    inbox: SharedInbox,
    default_timeout: u64,
}

#[interface(name = "org.freedesktop.Notifications")]
impl Notifications {
    fn notify(
        &mut self,
        app_name: &str,
        replaces_id: u32,
        app_icon: &str,
        summary: &str,
        body: &str,
        actions: &[&str],
        hints: std::collections::HashMap<String, zbus::OwnedVariant>,
        expire_timeout: i32,
    ) -> u32 {
        let _ = (app_icon, hints);
        let size = app_name.len() + summary.len() + body.len();
        if size > MAX_MSG_BYTES {
            return 0;
        }
        let mut pairs = Vec::new();
        let mut iter = actions.iter();
        while let (Some(k), Some(v)) = (iter.next(), iter.next()) {
            pairs.push(((*k).to_string(), (*v).to_string()));
        }
        let now_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);
        let timeout_ms = match expire_timeout {
            -1 => self.default_timeout,
            0 => 0,
            v if v > 0 => v as u64,
            _ => self.default_timeout,
        };
        let notice = Notice {
            id: replaces_id,
            app: app_name.to_string(),
            summary: summary.to_string(),
            body: body.to_string(),
            actions: pairs,
            created_ms: now_ms,
            timeout_ms,
        };
        let mut inbox = match self.inbox.lock() {
            Ok(g) => g,
            Err(e) => e.into_inner(),
        };
        if replaces_id != 0 && inbox.replace(notice.clone()) {
            return replaces_id;
        }
        inbox.push(notice)
    }

    fn close_notification(&mut self, id: u32) {
        match self.inbox.lock() {
            Ok(mut g) => g.close(id),
            Err(e) => e.into_inner().close(id),
        }
    }

    fn get_capabilities(&self) -> Vec<&'static str> {
        vec!["body", "actions", "persistence"]
    }

    fn get_server_information(&self) -> (String, String, String, String) {
        (
            "icedcoffee".into(),
            "icedcoffee".into(),
            "0.1.0".into(),
            "1.2".into(),
        )
    }
}

/// Runs the notification service on a background thread when enabled.
pub fn spawn_notification_service(inbox: SharedInbox, default_timeout: u64) {
    std::thread::spawn(move || {
        let rt = match tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
        {
            Ok(r) => r,
            Err(_) => return,
        };
        rt.block_on(async move {
            let iface = Notifications {
                inbox,
                default_timeout,
            };
            let builder = Builder::session()
                .name("org.freedesktop.Notifications")
                .serve_at("/org/freedesktop/Notifications", iface);
            let conn = match builder.build().await {
                Ok(c) => c,
                Err(_) => return,
            };
            std::future::pending::<()>().await;
            let _ = conn;
        });
    });
}
