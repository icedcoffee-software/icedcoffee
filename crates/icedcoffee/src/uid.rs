//! Current user id for runtime socket paths.

/// Returns the real user id of this process.
pub fn current_uid() -> u32 {
    #[cfg(unix)]
    {
        let uid = unsafe { libc::getuid() };
        if uid > 0 {
            return uid;
        }
    }
    uid_from_proc().unwrap_or(0)
}

fn uid_from_proc() -> Option<u32> {
    let text = std::fs::read_to_string("/proc/self/status").ok()?;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("Uid:") {
            let first = rest.split_whitespace().next()?;
            return first.parse().ok();
        }
    }
    None
}
