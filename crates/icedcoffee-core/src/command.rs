//! Periodic command definitions and output sanitization.

use thiserror::Error;

/// Validated command specification for bar modules.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandSpec {
    pub name: String,
    pub argv: Vec<String>,
    pub interval_ms: u64,
    pub timeout_ms: u64,
}

/// Errors from command validation.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum CommandError {
    /// Name failed pattern or length checks.
    #[error("invalid command name")]
    InvalidName,
    /// argv length or content is invalid.
    #[error("invalid argv")]
    InvalidArgv,
    /// interval_ms out of range.
    #[error("invalid interval_ms")]
    InvalidInterval,
    /// timeout_ms out of range.
    #[error("invalid timeout_ms")]
    InvalidTimeout,
    /// Program basename is a shell.
    #[error("shell interpreter not allowed")]
    ShellInterpreter,
}

const SHELLS: &[&str] = &[
    "sh", "bash", "dash", "zsh", "fish", "ksh", "csh", "tcsh", "busybox",
];

const WRAPPERS: &[&str] = &[
    "env", "nice", "nohup", "timeout", "stdbuf", "ionice", "setsid", "watch",
];

fn basename(argv0: &str) -> &str {
    argv0.rsplit('/').next().unwrap_or(argv0)
}

fn is_shell_basename(argv0: &str) -> bool {
    SHELLS.contains(&basename(argv0))
}

fn rejects_shell(argv: &[String]) -> bool {
    let Some(first) = argv.first() else {
        return false;
    };
    if is_shell_basename(first) {
        return true;
    }
    if !WRAPPERS.contains(&basename(first)) {
        return false;
    }
    argv.iter()
        .skip(1)
        .any(|arg| arg == "-c" || is_shell_basename(arg))
}

fn valid_name(name: &str) -> bool {
    if name.is_empty() || name.len() > 32 {
        return false;
    }
    name.bytes()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

fn valid_arg(arg: &str) -> bool {
    !arg.is_empty() && arg.len() <= 512 && !arg.bytes().any(|b| b == 0 || b == b'\n')
}

/// Validates a command entry from config.
pub fn validate_command(
    name: &str,
    argv: &[String],
    interval_ms: u64,
    timeout_ms: u64,
) -> Result<CommandSpec, CommandError> {
    if !valid_name(name) {
        return Err(CommandError::InvalidName);
    }
    if argv.is_empty() || argv.len() > 16 {
        return Err(CommandError::InvalidArgv);
    }
    for arg in argv {
        if !valid_arg(arg) {
            return Err(CommandError::InvalidArgv);
        }
    }
    if rejects_shell(argv) {
        return Err(CommandError::ShellInterpreter);
    }
    if !(250..=86_400_000).contains(&interval_ms) {
        return Err(CommandError::InvalidInterval);
    }
    if !(100..=30_000).contains(&timeout_ms) {
        return Err(CommandError::InvalidTimeout);
    }
    Ok(CommandSpec {
        name: name.to_string(),
        argv: argv.to_vec(),
        interval_ms,
        timeout_ms,
    })
}

/// Collapses command output to a single safe line.
pub fn sanitize_output(raw: &str) -> String {
    let line = raw.lines().next().unwrap_or("");
    let trimmed = line.trim();
    let filtered: String = trimmed
        .chars()
        .filter(|c| {
            let u = *c as u32;
            u == 9 || u >= 32
        })
        .collect();
    if filtered.len() > 80 {
        filtered.chars().take(80).collect()
    } else {
        filtered
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_command() {
        let spec = validate_command("cpu-temp", &["sensors".into()], 1000, 5000).unwrap();
        assert_eq!(spec.name, "cpu-temp");
    }

    #[test]
    fn reject_shell() {
        let err = validate_command("x", &["bash".into(), "-c".into()], 1000, 5000);
        assert_eq!(err, Err(CommandError::ShellInterpreter));
        let wrapped = validate_command(
            "x",
            &["env".into(), "bash".into(), "-c".into(), "id".into()],
            1000,
            5000,
        );
        assert_eq!(wrapped, Err(CommandError::ShellInterpreter));
    }

    #[test]
    fn sanitize_trims_and_caps() {
        let out = sanitize_output("  hello \n world ");
        assert_eq!(out, "hello");
        let long = "a".repeat(100);
        assert_eq!(sanitize_output(&long).len(), 80);
    }
}
