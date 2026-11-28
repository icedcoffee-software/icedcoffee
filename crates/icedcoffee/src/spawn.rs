//! Validates argv before spawning a child process.

use thiserror::Error;

const SHELLS: &[&str] = &[
    "sh", "bash", "dash", "zsh", "fish", "ksh", "csh", "tcsh", "busybox",
];

const WRAPPERS: &[&str] = &[
    "env", "nice", "nohup", "timeout", "stdbuf", "ionice", "setsid", "watch",
];

/// Rejection reason for a spawn request.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum SpawnError {
    /// argv is empty.
    #[error("empty argv")]
    EmptyArgv,
    /// First program is a shell interpreter.
    #[error("shell interpreter")]
    Shell,
    /// The process could not be started.
    #[error("spawn failed")]
    Io,
}

fn basename(argv0: &str) -> &str {
    argv0.rsplit('/').next().unwrap_or(argv0)
}

fn is_shell(arg: &str) -> bool {
    SHELLS.contains(&basename(arg))
}

fn rejects_shell(argv: &[String]) -> bool {
    let Some(first) = argv.first() else {
        return false;
    };
    if is_shell(first) {
        return true;
    }
    if !WRAPPERS.contains(&basename(first)) {
        return false;
    }
    argv.iter().skip(1).any(|a| a == "-c" || is_shell(a))
}

/// Ensures `argv` is safe to pass to `Command::new`.
pub fn validate_spawn_argv(argv: &[String]) -> Result<(), SpawnError> {
    if argv.is_empty() {
        return Err(SpawnError::EmptyArgv);
    }
    if rejects_shell(argv) {
        return Err(SpawnError::Shell);
    }
    Ok(())
}

/// Spawns a validated process without a shell.
pub fn spawn_argv(argv: &[String]) -> Result<std::process::Child, SpawnError> {
    validate_spawn_argv(argv)?;
    let mut cmd = std::process::Command::new(&argv[0]);
    for arg in argv.iter().skip(1) {
        cmd.arg(arg);
    }
    cmd.spawn().map_err(|_| SpawnError::Io)
}

/// Runs argv and returns capped stdout. The caller should use a worker thread.
pub fn capture_argv(argv: &[String], timeout_ms: u64) -> Result<String, SpawnError> {
    validate_spawn_argv(argv)?;
    let mut cmd = std::process::Command::new(&argv[0]);
    cmd.args(argv.iter().skip(1))
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null());
    let mut child = cmd.spawn().map_err(|_| SpawnError::Io)?;
    let started = std::time::Instant::now();
    let limit = std::time::Duration::from_millis(timeout_ms);
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) => {
                if started.elapsed() >= limit {
                    let _ = child.kill();
                    let _ = child.wait();
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            Err(_) => break,
        }
    }
    let mut bytes = Vec::new();
    if let Some(stdout) = child.stdout.take() {
        use std::io::Read;
        let _ = stdout.take(4096).read_to_end(&mut bytes);
    }
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}
