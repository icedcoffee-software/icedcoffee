//! Touch gesture tracking and hit targets.

use crate::config::{Config, KeyboardMode, TouchMode};

/// Touch timing and distance thresholds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TouchPolicy {
    pub min_target: u16,
    pub long_press_ms: u16,
    pub swipe_px: u16,
    pub double_tap_ms: u16,
    pub slop_px: u8,
}

/// Builds touch policy from configuration.
pub fn policy_from(config: &Config) -> TouchPolicy {
    let i = &config.input;
    TouchPolicy {
        min_target: i.min_target,
        long_press_ms: i.long_press_ms,
        swipe_px: i.swipe_px,
        double_tap_ms: i.double_tap_ms,
        slop_px: i.slop_px,
    }
}

/// Pointer device kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PointerKind {
    /// Mouse pointer.
    Mouse,
    /// Finger touch.
    Touch,
    /// Stylus pen.
    Pen,
}

/// Pointer event phase.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// Press down.
    Down,
    /// Move while down.
    Move,
    /// Release.
    Up,
    /// Cancelled contact.
    Cancel,
}

/// Raw pointer sample from the platform.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sample {
    pub kind: PointerKind,
    pub phase: Phase,
    pub id: u64,
    pub x: i32,
    pub y: i32,
    pub time_ms: u64,
}

/// Dominant swipe axis.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// Swipe left.
    Left,
    /// Swipe right.
    Right,
    /// Swipe up.
    Up,
    /// Swipe down.
    Down,
}

/// Recognized gesture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Gesture {
    /// Single tap.
    Tap { id: u64, x: i32, y: i32 },
    /// Double tap on the same contact.
    DoubleTap { id: u64, x: i32, y: i32 },
    /// Long press without swipe.
    LongPress { id: u64, x: i32, y: i32 },
    /// Swipe release.
    Swipe {
        id: u64,
        direction: Direction,
        x: i32,
        y: i32,
    },
}

#[derive(Debug, Clone)]
struct Contact {
    down_x: i32,
    down_y: i32,
    last_x: i32,
    last_y: i32,
    down_ms: u64,
    long_fired: bool,
}

/// Multi-pointer gesture tracker.
pub struct Tracker {
    policy: TouchPolicy,
    contacts: std::collections::HashMap<u64, Contact>,
    last_taps: std::collections::HashMap<(PointerKind, u64), (u64, i32, i32)>,
}

impl Tracker {
    /// Creates a tracker with the given policy.
    pub fn new(policy: TouchPolicy) -> Self {
        Self {
            policy,
            contacts: std::collections::HashMap::new(),
            last_taps: std::collections::HashMap::new(),
        }
    }

    fn slop_i32(&self) -> i32 {
        i32::from(self.policy.slop_px)
    }

    fn moved_beyond_slop(&self, c: &Contact, x: i32, y: i32) -> bool {
        let dx = (x - c.down_x).abs();
        let dy = (y - c.down_y).abs();
        dx > self.slop_i32() || dy > self.slop_i32()
    }

    fn swipe_direction(&self, c: &Contact, x: i32, y: i32) -> Option<Direction> {
        let dx = x - c.down_x;
        let dy = y - c.down_y;
        let dist = dx.abs().max(dy.abs());
        if dist < i32::from(self.policy.swipe_px) {
            return None;
        }
        if dx.abs() >= dy.abs() {
            if dx >= 0 {
                Some(Direction::Right)
            } else {
                Some(Direction::Left)
            }
        } else if dy >= 0 {
            Some(Direction::Down)
        } else {
            Some(Direction::Up)
        }
    }

    fn near(&self, x1: i32, y1: i32, x2: i32, y2: i32) -> bool {
        let slop = self.slop_i32();
        (x1 - x2).abs() <= slop && (y1 - y2).abs() <= slop
    }

    /// Feeds a pointer sample and returns any gestures.
    pub fn push(&mut self, sample: Sample) -> Vec<Gesture> {
        let mut out = Vec::new();
        match sample.phase {
            Phase::Cancel => {
                self.contacts.remove(&sample.id);
            }
            Phase::Down => {
                self.contacts.insert(
                    sample.id,
                    Contact {
                        down_x: sample.x,
                        down_y: sample.y,
                        last_x: sample.x,
                        last_y: sample.y,
                        down_ms: sample.time_ms,
                        long_fired: false,
                    },
                );
            }
            Phase::Move => {
                let slop = self.slop_i32();
                let threshold = u64::from(self.policy.long_press_ms);
                if let Some(c) = self.contacts.get_mut(&sample.id) {
                    c.last_x = sample.x;
                    c.last_y = sample.y;
                    let dx = (sample.x - c.down_x).abs();
                    let dy = (sample.y - c.down_y).abs();
                    if !c.long_fired
                        && dx <= slop
                        && dy <= slop
                        && sample.time_ms.saturating_sub(c.down_ms) >= threshold
                    {
                        c.long_fired = true;
                        out.push(Gesture::LongPress {
                            id: sample.id,
                            x: sample.x,
                            y: sample.y,
                        });
                    }
                }
            }
            Phase::Up => {
                if let Some(c) = self.contacts.remove(&sample.id)
                    && !c.long_fired
                {
                    if let Some(dir) = self.swipe_direction(&c, sample.x, sample.y) {
                        out.push(Gesture::Swipe {
                            id: sample.id,
                            direction: dir,
                            x: sample.x,
                            y: sample.y,
                        });
                    } else if !self.moved_beyond_slop(&c, sample.x, sample.y) {
                        let held = sample.time_ms.saturating_sub(c.down_ms);
                        if held <= u64::from(self.policy.long_press_ms) {
                            let key = (sample.kind, sample.id);
                            let is_double = self.last_taps.get(&key).is_some_and(|(t, tx, ty)| {
                                sample.time_ms.saturating_sub(*t)
                                    <= u64::from(self.policy.double_tap_ms)
                                    && self.near(sample.x, sample.y, *tx, *ty)
                            });
                            if is_double {
                                self.last_taps.remove(&key);
                                out.push(Gesture::DoubleTap {
                                    id: sample.id,
                                    x: sample.x,
                                    y: sample.y,
                                });
                            } else {
                                self.last_taps
                                    .insert(key, (sample.time_ms, sample.x, sample.y));
                                out.push(Gesture::Tap {
                                    id: sample.id,
                                    x: sample.x,
                                    y: sample.y,
                                });
                            }
                        }
                    }
                }
            }
        }
        out
    }

    /// Emits long-press gestures for held contacts.
    pub fn poll(&mut self, now_ms: u64) -> Vec<Gesture> {
        let mut out = Vec::new();
        let slop = self.slop_i32();
        let threshold = u64::from(self.policy.long_press_ms);
        let swipe = i32::from(self.policy.swipe_px);
        for (&id, c) in &mut self.contacts {
            if c.long_fired {
                continue;
            }
            let dx = (c.last_x - c.down_x).abs();
            let dy = (c.last_y - c.down_y).abs();
            if dx > slop || dy > slop || dx.abs().max(dy.abs()) >= swipe {
                continue;
            }
            if now_ms.saturating_sub(c.down_ms) >= threshold {
                c.long_fired = true;
                out.push(Gesture::LongPress {
                    id,
                    x: c.last_x,
                    y: c.last_y,
                });
            }
        }
        out
    }
}

use crate::layout::Rect;

/// Grows `rect` to at least `min` pixels per side around its center.
pub fn expand_to_target(rect: Rect, min: u32) -> Rect {
    let mut w = rect.width;
    let mut h = rect.height;
    if w < min {
        w = min;
    }
    if h < min {
        h = min;
    }
    let cx = rect.x + rect.width as i32 / 2;
    let cy = rect.y + rect.height as i32 / 2;
    Rect {
        x: cx - w as i32 / 2,
        y: cy - h as i32 / 2,
        width: w,
        height: h,
    }
}

/// Hit test with half-open right and bottom edges.
pub fn contains(rect: &Rect, x: i32, y: i32) -> bool {
    x >= rect.x && y >= rect.y && x < rect.x + rect.width as i32 && y < rect.y + rect.height as i32
}

/// Whether touch mode is active.
pub fn resolve_touch(mode: TouchMode, device_present: bool, touch_seen: bool) -> bool {
    match mode {
        TouchMode::Off => false,
        TouchMode::On => true,
        TouchMode::Auto => device_present || touch_seen,
    }
}

/// Whether the on-screen keyboard should show.
pub fn keyboard_visible(
    mode: KeyboardMode,
    touch: bool,
    field_focused: bool,
    toggled: bool,
) -> bool {
    if toggled {
        return true;
    }
    match mode {
        KeyboardMode::Never => false,
        KeyboardMode::Always => field_focused,
        KeyboardMode::Auto => touch && field_focused,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn policy() -> TouchPolicy {
        TouchPolicy {
            min_target: 44,
            long_press_ms: 450,
            swipe_px: 48,
            double_tap_ms: 280,
            slop_px: 8,
        }
    }

    #[test]
    fn tap_gesture() {
        let mut t = Tracker::new(policy());
        t.push(Sample {
            kind: PointerKind::Touch,
            phase: Phase::Down,
            id: 1,
            x: 10,
            y: 10,
            time_ms: 0,
        });
        let g = t.push(Sample {
            kind: PointerKind::Touch,
            phase: Phase::Up,
            id: 1,
            x: 10,
            y: 10,
            time_ms: 50,
        });
        assert!(matches!(g.first(), Some(Gesture::Tap { .. })));
    }

    #[test]
    fn contains_half_open() {
        let r = Rect {
            x: 0,
            y: 0,
            width: 10,
            height: 10,
        };
        assert!(contains(&r, 0, 0));
        assert!(!contains(&r, 10, 10));
    }

    #[test]
    fn resolve_auto() {
        assert!(resolve_touch(TouchMode::Auto, true, false));
        assert!(!resolve_touch(TouchMode::Off, true, true));
    }

    #[test]
    fn keyboard_toggled() {
        assert!(keyboard_visible(KeyboardMode::Never, false, false, true));
    }
}
