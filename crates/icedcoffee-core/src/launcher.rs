//! Desktop entry parsing and launcher ranking.

use thiserror::Error;

use crate::keyboard::KeyEffect;

/// Catalog entry from a desktop file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    pub generic: String,
    pub keywords: Vec<String>,
    pub icon: String,
    pub exec: Vec<String>,
    pub terminal: bool,
    pub desktop_id: String,
}

/// Exec field parse error.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ExecError {
    /// Unknown percent code.
    #[error("unknown exec field code")]
    UnknownCode,
    /// Invalid token content.
    #[error("invalid exec token")]
    InvalidToken,
    /// Shell interpreter not allowed.
    #[error("shell interpreter")]
    ShellInterpreter,
}

const SHELLS: &[&str] = &[
    "sh", "bash", "dash", "zsh", "fish", "ksh", "csh", "tcsh", "busybox",
];

fn unescape_field(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('s') => out.push(' '),
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some('r') => out.push('\r'),
                Some('\\') => out.push('\\'),
                Some(o) => {
                    out.push('\\');
                    out.push(o);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn pick_name(map: &std::collections::HashMap<String, String>) -> Option<String> {
    map.get("Name")
        .cloned()
        .or_else(|| {
            map.iter()
                .find(|(k, _)| k.starts_with("Name") && !k.contains('['))
                .map(|(_, v)| v.clone())
        })
        .or_else(|| {
            map.iter()
                .find(|(k, _)| k.starts_with("Name["))
                .map(|(_, v)| v.clone())
        })
}

/// Parses a freedesktop `.desktop` file.
pub fn parse_desktop(text: &str) -> Option<Entry> {
    let mut in_entry = false;
    let mut map: std::collections::HashMap<String, String> = std::collections::HashMap::new();
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') && line.ends_with(']') {
            in_entry = line == "[Desktop Entry]";
            continue;
        }
        if !in_entry || line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        map.insert(k.trim().to_string(), unescape_field(v.trim()));
    }
    let ty = map.get("Type")?;
    if ty != "Application" {
        return None;
    }
    if map.get("NoDisplay").is_some_and(|v| v == "true") {
        return None;
    }
    if map.get("Hidden").is_some_and(|v| v == "true") {
        return None;
    }
    let name = pick_name(&map)?;
    let exec_raw = map.get("Exec")?;
    let icon = map.get("Icon").cloned().unwrap_or_default();
    let path = map.get("Path").cloned().unwrap_or_default();
    let exec = parse_exec(exec_raw, &name, &icon, &path).ok()?;
    let terminal = map.get("Terminal").is_some_and(|v| v == "true");
    let desktop_id = map
        .get("Desktop Entry")
        .cloned()
        .unwrap_or_else(|| name.clone());
    Some(Entry {
        name,
        generic: map.get("GenericName").cloned().unwrap_or_default(),
        keywords: map
            .get("Keywords")
            .map(|k| {
                k.split(';')
                    .filter(|s| !s.is_empty())
                    .map(String::from)
                    .collect()
            })
            .unwrap_or_default(),
        icon,
        exec,
        terminal,
        desktop_id: map.get("X-Desktop-File").cloned().unwrap_or(desktop_id),
    })
}

fn shell_base(argv0: &str) -> bool {
    let base = argv0.rsplit('/').next().unwrap_or(argv0);
    SHELLS.contains(&base)
}

/// Expands a desktop `Exec` line into argv.
pub fn parse_exec(
    exec: &str,
    name: &str,
    icon: &str,
    path: &str,
) -> Result<Vec<String>, ExecError> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut in_quote = false;
    let mut chars = exec.chars().peekable();
    while let Some(c) = chars.next() {
        if in_quote {
            if c == '\\' {
                if let Some(n) = chars.next() {
                    current.push(n);
                }
            } else if c == '"' {
                in_quote = false;
            } else {
                current.push(c);
            }
        } else if c == '"' {
            in_quote = true;
        } else if c.is_whitespace() {
            if !current.is_empty() {
                tokens.push(std::mem::take(&mut current));
            }
        } else if c == '\\' {
            if let Some(n) = chars.next() {
                current.push(n);
            }
        } else {
            current.push(c);
        }
    }
    if !current.is_empty() {
        tokens.push(current);
    }
    let mut out = Vec::new();
    for tok in tokens {
        out.extend(expand_exec_token(&tok, name, icon, path)?);
    }
    for t in &out {
        if t.bytes().any(|b| b == 0 || b == b'\n') {
            return Err(ExecError::InvalidToken);
        }
    }
    if rejects_shell(&out) {
        return Err(ExecError::ShellInterpreter);
    }
    Ok(out)
}

fn rejects_shell(argv: &[String]) -> bool {
    let Some(first) = argv.first() else {
        return false;
    };
    if shell_base(first) {
        return true;
    }
    const WRAPPERS: &[&str] = &[
        "env", "nice", "nohup", "timeout", "stdbuf", "ionice", "setsid", "watch",
    ];
    let base = first.rsplit('/').next().unwrap_or(first);
    if !WRAPPERS.contains(&base) {
        return false;
    }
    argv.iter()
        .skip(1)
        .any(|arg| arg == "-c" || shell_base(arg))
}

fn expand_exec_token(
    tok: &str,
    name: &str,
    icon: &str,
    path: &str,
) -> Result<Vec<String>, ExecError> {
    let mut out = String::new();
    let mut parts: Vec<String> = Vec::new();
    let bytes = tok.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            if i + 1 >= bytes.len() {
                return Err(ExecError::UnknownCode);
            }
            match bytes[i + 1] as char {
                '%' => out.push('%'),
                'f' | 'F' | 'u' | 'U' | 'd' | 'D' | 'n' | 'N' | 'v' | 'm' => {}
                'i' => {
                    if !out.is_empty() {
                        parts.push(std::mem::take(&mut out));
                    }
                    if !icon.is_empty() {
                        parts.push("--icon".into());
                        parts.push(icon.to_string());
                    }
                }
                'c' => out.push_str(name),
                'k' => out.push_str(path),
                _ => return Err(ExecError::UnknownCode),
            }
            i += 2;
        } else {
            out.push(bytes[i] as char);
            i += 1;
        }
    }
    if !out.is_empty() {
        parts.push(out);
    }
    Ok(parts)
}

fn subsequence_score(hay: &str, needle: &str) -> Option<u32> {
    let h: Vec<char> = hay.to_lowercase().chars().collect();
    let n: Vec<char> = needle.to_lowercase().chars().collect();
    if n.is_empty() {
        return Some(0);
    }
    let mut score = 0u32;
    let mut ni = 0;
    for (hi, &hc) in h.iter().enumerate() {
        if ni < n.len() && hc == n[ni] {
            score += 1;
            if hi == ni {
                score += 2;
            }
            ni += 1;
        }
    }
    if ni == n.len() { Some(score) } else { None }
}

fn prefix_bonus(name: &str, query: &str) -> u32 {
    if name.to_lowercase().starts_with(&query.to_lowercase()) {
        1000
    } else {
        0
    }
}

/// Ranks `entries` against `query` and returns indexes best first.
pub fn rank(query: &str, entries: &[Entry]) -> Vec<usize> {
    if query.len() > 256 {
        return Vec::new();
    }
    let q = query.trim();
    if q.is_empty() {
        let mut idx: Vec<usize> = (0..entries.len()).collect();
        idx.sort_by(|&a, &b| entries[a].name.cmp(&entries[b].name));
        return idx;
    }
    let mut scored: Vec<(usize, u32, String)> = Vec::new();
    for (i, e) in entries.iter().enumerate() {
        let mut best = 0u32;
        if let Some(s) = subsequence_score(&e.name, q) {
            best = best.max(s + prefix_bonus(&e.name, q) + 400);
        }
        if let Some(s) = subsequence_score(&e.generic, q) {
            best = best.max(s + 200);
        }
        for kw in &e.keywords {
            if let Some(s) = subsequence_score(kw, q) {
                best = best.max(s + 100);
            }
        }
        if let Some(base) = e.exec.first().and_then(|a| a.rsplit('/').next())
            && let Some(s) = subsequence_score(base, q)
        {
            best = best.max(s + 50);
        }
        if best > 0 {
            scored.push((i, best, e.name.clone()));
        }
    }
    scored.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.2.cmp(&b.2)));
    scored.into_iter().map(|(i, _, _)| i).collect()
}

/// Launcher UI state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LauncherState {
    pub query: String,
    pub cursor: usize,
    pub selected: usize,
    pub results: Vec<usize>,
}

impl LauncherState {
    /// Creates empty launcher state.
    pub fn new() -> Self {
        Self {
            query: String::new(),
            cursor: 0,
            selected: 0,
            results: Vec::new(),
        }
    }

    /// Replaces the query and refreshes results.
    pub fn set_query(&mut self, query: String, entries: &[Entry]) {
        self.query = if query.len() > 256 {
            query.chars().take(256).collect()
        } else {
            query
        };
        self.cursor = self.query.len();
        self.results = rank(&self.query, entries);
        if self.selected >= self.results.len() {
            self.selected = 0;
        }
    }

    /// Moves the selection by `delta`.
    pub fn move_selection(&mut self, delta: i32) {
        if self.results.is_empty() {
            return;
        }
        let len = self.results.len() as i32;
        let next = (self.selected as i32 + delta).rem_euclid(len);
        self.selected = next as usize;
    }

    /// Returns the selected catalog entry index.
    pub fn selected_entry(&self) -> Option<usize> {
        self.results.get(self.selected).copied()
    }

    /// Applies a keyboard effect to the query field.
    pub fn apply_text_effect(&mut self, effect: KeyEffect, entries: &[Entry]) -> Option<KeyEffect> {
        match effect {
            KeyEffect::TextChanged => {
                self.results = rank(&self.query, entries);
                if self.selected >= self.results.len() {
                    self.selected = 0;
                }
                Some(effect)
            }
            KeyEffect::Submit => Some(effect),
            other => Some(other),
        }
    }

    /// Nudges query cursor position.
    pub fn nudge(&mut self, delta: i32) {
        let new = (self.cursor as i32 + delta).clamp(0, self.query.len() as i32);
        self.cursor = new as usize;
        if !self.query.is_char_boundary(self.cursor) {
            self.cursor = self
                .query
                .char_indices()
                .map(|(i, _)| i)
                .find(|&i| i >= self.cursor)
                .unwrap_or(self.query.len());
        }
    }
}

impl Default for LauncherState {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entries() -> Vec<Entry> {
        vec![
            Entry {
                name: "Firefox".into(),
                generic: String::new(),
                keywords: vec![],
                icon: String::new(),
                exec: vec!["firefox".into()],
                terminal: false,
                desktop_id: "ff".into(),
            },
            Entry {
                name: "Files".into(),
                generic: String::new(),
                keywords: vec![],
                icon: String::new(),
                exec: vec!["nautilus".into()],
                terminal: false,
                desktop_id: "files".into(),
            },
        ]
    }

    #[test]
    fn rank_fir() {
        let r = rank("fir", &entries());
        assert_eq!(r[0], 0);
    }

    #[test]
    fn rank_files() {
        let r = rank("files", &entries());
        assert_eq!(r[0], 1);
    }

    #[test]
    fn parse_exec_basic() {
        let v = parse_exec("app %c", "Name", "", "").unwrap();
        assert_eq!(v[0], "app");
        assert_eq!(v[1], "Name");
    }

    #[test]
    fn parse_exec_rejects_env_shell() {
        let err = parse_exec("env bash -c id", "Name", "", "");
        assert_eq!(err, Err(ExecError::ShellInterpreter));
    }
}
