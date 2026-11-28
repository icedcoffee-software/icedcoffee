//! Bar, dock, and notification layout geometry.

use crate::config::Edge;

/// Rectangle in screen coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

/// Output dimensions in pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Output {
    pub width: u32,
    pub height: u32,
}

/// Computes the bar rectangle for the given edge and visibility.
pub fn place_bar(
    edge: Edge,
    output: Output,
    thickness: u32,
    margin: u32,
    hidden: bool,
    peek: u32,
) -> Rect {
    let eff = if hidden { peek } else { thickness };
    match edge {
        Edge::Top => Rect {
            x: margin as i32,
            y: margin as i32,
            width: output.width.saturating_sub(margin * 2),
            height: eff,
        },
        Edge::Bottom => Rect {
            x: margin as i32,
            y: output.height as i32 - margin as i32 - eff as i32,
            width: output.width.saturating_sub(margin * 2),
            height: eff,
        },
        Edge::Left => Rect {
            x: margin as i32,
            y: margin as i32,
            width: eff,
            height: output.height.saturating_sub(margin * 2),
        },
        Edge::Right => Rect {
            x: output.width as i32 - margin as i32 - eff as i32,
            y: margin as i32,
            width: eff,
            height: output.height.saturating_sub(margin * 2),
        },
    }
}

/// Computes the dock strip along an edge.
pub fn place_dock(edge: Edge, output: Output, thickness: u32, margin: u32) -> Rect {
    match edge {
        Edge::Top => Rect {
            x: margin as i32,
            y: margin as i32,
            width: output.width.saturating_sub(margin * 2),
            height: thickness,
        },
        Edge::Bottom => Rect {
            x: margin as i32,
            y: output.height as i32 - margin as i32 - thickness as i32,
            width: output.width.saturating_sub(margin * 2),
            height: thickness,
        },
        Edge::Left => Rect {
            x: margin as i32,
            y: margin as i32,
            width: thickness,
            height: output.height.saturating_sub(margin * 2),
        },
        Edge::Right => Rect {
            x: output.width as i32 - margin as i32 - thickness as i32,
            y: margin as i32,
            width: thickness,
            height: output.height.saturating_sub(margin * 2),
        },
    }
}

/// Centers a window inside the output, clamped to fit.
pub fn place_center(output: Output, width: u32, height: u32) -> Rect {
    let w = width.min(output.width);
    let h = height.min(output.height);
    let x = (output.width.saturating_sub(w) / 2) as i32;
    let y = (output.height.saturating_sub(h) / 2) as i32;
    Rect {
        x,
        y,
        width: w,
        height: h,
    }
}

/// Stacks notification cards from a corner without overlap.
pub fn stack_notes(
    output: Output,
    width: u32,
    heights: &[u32],
    gap: u32,
    margin: u32,
    from_top: bool,
    at_end: bool,
) -> Vec<Rect> {
    let x = if at_end {
        output.width as i32 - margin as i32 - width as i32
    } else {
        margin as i32
    };
    let mut rects = Vec::with_capacity(heights.len());
    let mut cursor = margin;
    for &h in heights {
        let y = if from_top {
            cursor as i32
        } else {
            output.height as i32 - cursor as i32 - h as i32
        };
        rects.push(Rect {
            x,
            y,
            width,
            height: h,
        });
        cursor += h + gap;
    }
    rects
}

/// Auto-hide state for the bar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AutoHide {
    enabled: bool,
    delay_ms: u64,
    pointer_inside: bool,
    leave_at_ms: Option<u64>,
    hidden: bool,
}

impl AutoHide {
    /// Creates auto-hide settings from config.
    pub fn new(enabled: bool, delay_ms: u64) -> Self {
        Self {
            enabled,
            delay_ms,
            pointer_inside: false,
            leave_at_ms: None,
            hidden: false,
        }
    }

    /// Updates pointer presence at `now_ms`.
    pub fn pointer(&mut self, inside: bool, now_ms: u64) {
        self.pointer_inside = inside;
        if !self.enabled {
            return;
        }
        if inside {
            self.hidden = false;
            self.leave_at_ms = None;
        } else {
            self.leave_at_ms = Some(now_ms + self.delay_ms);
        }
    }

    /// Advances timers at `now_ms`.
    pub fn tick(&mut self, now_ms: u64) {
        if !self.enabled || self.pointer_inside {
            return;
        }
        if let Some(at) = self.leave_at_ms
            && now_ms >= at
        {
            self.hidden = true;
        }
    }

    /// Whether the bar should be shown.
    pub fn shown(&self) -> bool {
        if !self.enabled {
            return true;
        }
        if self.pointer_inside {
            return true;
        }
        !self.hidden
    }
}

/// Bar thickness with touch minimum target sizing.
pub fn bar_thickness(configured: u16, touch: bool, min_target: u16) -> u16 {
    if touch {
        configured.max(min_target)
    } else {
        configured
    }
}

/// Content padding for touch vs mouse.
pub fn pad(touch: bool) -> u16 {
    if touch { 12 } else { 8 }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn out() -> Output {
        Output {
            width: 1920,
            height: 1080,
        }
    }

    #[test]
    fn bar_top_visible() {
        let r = place_bar(Edge::Top, out(), 34, 6, false, 3);
        assert_eq!(r.y, 6);
        assert_eq!(r.height, 34);
        assert_eq!(r.width, 1908);
    }

    #[test]
    fn bar_top_hidden_peek() {
        let r = place_bar(Edge::Top, out(), 34, 6, true, 3);
        assert_eq!(r.height, 3);
    }

    #[test]
    fn bar_bottom() {
        let r = place_bar(Edge::Bottom, out(), 34, 6, false, 3);
        assert_eq!(r.y, 1080 - 6 - 34);
    }

    #[test]
    fn bar_left_right() {
        let l = place_bar(Edge::Left, out(), 34, 6, false, 3);
        assert_eq!(l.width, 34);
        let r = place_bar(Edge::Right, out(), 34, 6, false, 3);
        assert_eq!(r.x, 1920 - 6 - 34);
    }

    #[test]
    fn stack_no_overlap() {
        let rects = stack_notes(out(), 380, &[100, 100], 8, 6, true, true);
        assert_eq!(rects.len(), 2);
        assert_ne!(rects[0].y, rects[1].y);
    }

    #[test]
    fn auto_hide_delay() {
        let mut ah = AutoHide::new(true, 400);
        assert!(ah.shown());
        ah.pointer(false, 0);
        ah.tick(200);
        assert!(ah.shown());
        ah.tick(400);
        assert!(!ah.shown());
        ah.pointer(true, 500);
        assert!(ah.shown());
    }

    #[test]
    fn bar_thickness_touch() {
        assert_eq!(bar_thickness(30, true, 44), 44);
        assert_eq!(bar_thickness(50, true, 44), 50);
    }
}
