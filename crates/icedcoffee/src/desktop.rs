//! Desktop entry discovery.

use std::fs;
use std::path::{Path, PathBuf};

use icedcoffee_core::{Entry, parse_desktop};

const MAX_FILES: usize = 2000;
const MAX_BYTES: usize = 256 * 1024;

/// Loads application desktop entries from standard locations.
pub fn load_applications(extra_dirs: &[PathBuf]) -> Vec<Entry> {
    let mut out = Vec::new();
    let mut seen = 0usize;
    for dir in extra_dirs {
        load_dir(dir, &mut out, &mut seen);
        if seen >= MAX_FILES {
            break;
        }
    }
    out
}

fn load_dir(dir: &Path, out: &mut Vec<Entry>, seen: &mut usize) {
    let Ok(read) = fs::read_dir(dir) else {
        return;
    };
    for entry in read.flatten() {
        if *seen >= MAX_FILES {
            return;
        }
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if !name.ends_with(".desktop") {
            continue;
        }
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        if !meta.is_file() || meta.len() > MAX_BYTES as u64 {
            continue;
        }
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        if let Some(e) = parse_desktop(&text) {
            out.push(e);
            *seen += 1;
        }
    }
}
