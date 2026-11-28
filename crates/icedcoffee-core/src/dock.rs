//! Dock item merging.

use crate::launcher::Entry;

/// One icon in the dock.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DockItem {
    pub id: String,
    pub name: String,
    pub icon: String,
    pub pinned: bool,
    pub running: bool,
    pub argv: Vec<String>,
}

/// Builds dock items from pinned and running catalogs.
pub fn merge_dock(pinned: &[Entry], running: &[Entry]) -> Vec<DockItem> {
    let mut out = Vec::new();
    let mut matched_running = vec![false; running.len()];
    for p in pinned {
        let mut item = DockItem {
            id: p.desktop_id.clone(),
            name: p.name.clone(),
            icon: p.icon.clone(),
            pinned: true,
            running: false,
            argv: p.exec.clone(),
        };
        for (ri, r) in running.iter().enumerate() {
            if matched_running[ri] {
                continue;
            }
            let same_id = !p.desktop_id.is_empty() && p.desktop_id == r.desktop_id;
            let same_argv = p
                .exec
                .first()
                .zip(r.exec.first())
                .is_some_and(|(a, b)| a == b);
            if same_id || same_argv {
                item.running = true;
                matched_running[ri] = true;
                break;
            }
        }
        out.push(item);
    }
    for (ri, r) in running.iter().enumerate() {
        if matched_running[ri] {
            continue;
        }
        out.push(DockItem {
            id: r.desktop_id.clone(),
            name: r.name.clone(),
            icon: r.icon.clone(),
            pinned: false,
            running: true,
            argv: r.exec.clone(),
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn e(id: &str, name: &str, exec: &str) -> Entry {
        Entry {
            name: name.into(),
            generic: String::new(),
            keywords: vec![],
            icon: String::new(),
            exec: vec![exec.into()],
            terminal: false,
            desktop_id: id.into(),
        }
    }

    #[test]
    fn pinned_running_merge() {
        let pinned = vec![e("a", "App", "app")];
        let running = vec![e("a", "App", "app")];
        let d = merge_dock(&pinned, &running);
        assert_eq!(d.len(), 1);
        assert!(d[0].running);
    }
}
