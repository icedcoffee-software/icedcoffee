//! Notification inbox and sanitization.

use crate::touch::Direction;

/// One notification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    pub id: u32,
    pub app: String,
    pub summary: String,
    pub body: String,
    pub actions: Vec<(String, String)>,
    pub created_ms: u64,
    pub timeout_ms: u64,
}

/// Notification store with history.
#[derive(Debug, Clone)]
pub struct Inbox {
    history_cap: u16,
    items: Vec<Notice>,
    next_id: u32,
}

impl Inbox {
    /// Creates an inbox capped at `history_cap` stored notices.
    pub fn new(history_cap: u16) -> Self {
        Self {
            history_cap,
            items: Vec::new(),
            next_id: 1,
        }
    }

    fn sanitize_text(raw: &str, max: usize) -> String {
        let filtered: String = raw
            .chars()
            .filter(|c| {
                let u = *c as u32;
                u == 9 || u == 10 || u >= 32
            })
            .collect();
        if filtered.chars().count() > max {
            filtered.chars().take(max).collect()
        } else {
            filtered
        }
    }

    fn sanitize_notice(mut n: Notice) -> Notice {
        n.app = Self::sanitize_text(&n.app, 128);
        n.summary = Self::sanitize_text(&n.summary, 256);
        if n.summary.is_empty() {
            n.summary = "Notice".into();
        }
        n.body = Self::sanitize_text(&n.body, 2048);
        if n.actions.len() > 8 {
            n.actions.truncate(8);
        }
        n.actions = n
            .actions
            .into_iter()
            .map(|(k, v)| (Self::sanitize_text(&k, 64), Self::sanitize_text(&v, 64)))
            .collect();
        n
    }

    fn trim_history(&mut self) {
        while self.items.len() > self.history_cap as usize {
            let last = self.items.len() - 1;
            self.items.remove(last);
        }
    }

    /// Appends a notice and returns its id.
    pub fn push(&mut self, notice: Notice) -> u32 {
        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        let mut n = notice;
        n.id = id;
        n = Self::sanitize_notice(n);
        self.items.insert(0, n);
        self.trim_history();
        id
    }

    /// Replaces a notice when `id` is nonzero and known.
    pub fn replace(&mut self, notice: Notice) -> bool {
        if notice.id == 0 {
            return false;
        }
        let Some(pos) = self.items.iter().position(|n| n.id == notice.id) else {
            return false;
        };
        self.items[pos] = Self::sanitize_notice(notice);
        true
    }

    /// Removes a notice by id.
    pub fn close(&mut self, id: u32) {
        self.items.retain(|n| n.id != id);
    }

    /// Drops notices past their timeout relative to `now_ms`.
    pub fn expire(&mut self, now_ms: u64) {
        self.items
            .retain(|n| n.timeout_ms == 0 || now_ms.saturating_sub(n.created_ms) < n.timeout_ms);
    }

    /// Returns the newest `limit` notices, newest first.
    pub fn visible(&self, limit: usize) -> &[Notice] {
        let end = limit.min(self.items.len());
        &self.items[..end]
    }

    /// Entire stored history slice oldest to newest.
    pub fn all(&self) -> &[Notice] {
        &self.items
    }
}

/// Whether a swipe dismisses a notification card.
pub fn dismiss_direction(direction: Direction) -> bool {
    matches!(direction, Direction::Right | Direction::Up)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_summary_becomes_notice() {
        let mut inbox = Inbox::new(10);
        let id = inbox.push(Notice {
            id: 0,
            app: "a".into(),
            summary: String::new(),
            body: String::new(),
            actions: vec![],
            created_ms: 0,
            timeout_ms: 0,
        });
        assert_eq!(id, 1);
        assert_eq!(inbox.all()[0].summary, "Notice");
    }

    #[test]
    fn dismiss_swipe() {
        assert!(dismiss_direction(Direction::Right));
        assert!(!dismiss_direction(Direction::Left));
    }
}
