//! One-shot IPC client for the runtime socket.

use std::io::Write;
use std::os::unix::net::UnixStream;

use icedcoffee_core::runtime_socket;

use crate::uid;

/// Sends one line to the shell socket and closes the connection.
pub fn send_line(line: &str) -> std::io::Result<()> {
    let path = runtime_socket(
        std::env::var_os("XDG_RUNTIME_DIR")
            .map(std::path::PathBuf::from)
            .as_deref(),
        uid::current_uid(),
    );
    let mut stream = UnixStream::connect(&path)?;
    stream.write_all(line.as_bytes())?;
    stream.write_all(b"\n")?;
    stream.flush()?;
    Ok(())
}
