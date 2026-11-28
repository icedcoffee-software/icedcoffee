//! Unix socket IPC server for runtime control.

use std::io::Read;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::thread;

use icedcoffee_core::{IpcCommand, parse_ipc, runtime_socket};

use crate::uid;

/// Commands queued from IPC clients for the UI loop.
#[derive(Debug, Default, Clone)]
pub struct IpcMailbox {
    inner: Arc<Mutex<MailboxInner>>,
}

#[derive(Debug, Default, Clone)]
pub struct MailboxInner {
    pub reload: bool,
    pub quit: bool,
    pub toggle_launcher: bool,
    pub toggle_keyboard: bool,
    pub toggle_dock: bool,
    pub show_editor: bool,
    pub notify: Vec<(String, String, String)>,
}

impl IpcMailbox {
    /// Creates an empty mailbox.
    pub fn new() -> Self {
        Self {
            inner: Arc::new(Mutex::new(MailboxInner::default())),
        }
    }

    /// Drains pending commands and resets flags.
    pub fn drain(&self) -> crate::ipc_server::MailboxInner {
        match self.inner.lock() {
            Ok(mut g) => std::mem::take(&mut *g),
            Err(e) => std::mem::take(&mut *e.into_inner()),
        }
    }

    /// Starts listening on the runtime socket.
    pub fn spawn_listener(&self, xdg_runtime: Option<&Path>) -> std::io::Result<()> {
        let path = runtime_socket(xdg_runtime, uid::current_uid());
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
            let _ = std::fs::set_permissions(parent, std::fs::Permissions::from_mode(0o700));
        }
        let _ = std::fs::remove_file(&path);
        let listener = UnixListener::bind(&path)?;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600))?;
        let inner = Arc::clone(&self.inner);
        thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                handle_client(stream, &inner);
            }
        });
        Ok(())
    }
}

fn push_cmd(g: &mut MailboxInner, cmd: IpcCommand) {
    match cmd {
        IpcCommand::Reload => g.reload = true,
        IpcCommand::Quit => g.quit = true,
        IpcCommand::ToggleLauncher => g.toggle_launcher = true,
        IpcCommand::ToggleKeyboard => g.toggle_keyboard = true,
        IpcCommand::ToggleDock => g.toggle_dock = true,
        IpcCommand::ShowEditor => g.show_editor = true,
        IpcCommand::Notify { app, summary, body } => g.notify.push((app, summary, body)),
    }
}

fn handle_client(mut stream: UnixStream, inner: &Arc<Mutex<MailboxInner>>) {
    let mut buf = [0u8; 8192];
    let Ok(n) = stream.read(&mut buf) else {
        return;
    };
    if n == 0 || n > 8192 {
        return;
    };
    let line = match std::str::from_utf8(&buf[..n]) {
        Ok(s) => s.trim_end_matches('\n').trim_end_matches('\r'),
        Err(_) => return,
    };
    let Ok(cmd) = parse_ipc(line) else {
        return;
    };
    match inner.lock() {
        Ok(mut g) => push_cmd(&mut g, cmd),
        Err(e) => push_cmd(&mut e.into_inner(), cmd),
    }
}
