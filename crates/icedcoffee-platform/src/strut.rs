//! EWMH `_NET_WM_STRUT_PARTIAL` value computation.

use crate::geom::{Edge, Rect};

fn clamp_u32(value: i32, max: u32) -> u32 {
    if value <= 0 {
        return 0;
    }
    let capped = value.min(max as i32) as u32;
    capped.min(max)
}

fn span_start_end(origin: i32, length: u32, axis_max: u32) -> (u32, u32) {
    if length == 0 || axis_max == 0 {
        return (0, 0);
    }
    let start = clamp_u32(origin, axis_max.saturating_sub(1));
    let end_i = origin.saturating_add(length as i32).saturating_sub(1);
    let end = clamp_u32(end_i, axis_max.saturating_sub(1));
    (start, end.max(start))
}

/// Builds the twelve `_NET_WM_STRUT_PARTIAL` values for a dock on one screen edge.
///
/// Order is left, right, top, bottom, left start y, left end y, right start y,
/// right end y, top start x, top end x, bottom start x, bottom end x.
pub fn strut_partial(edge: Edge, bar: Rect, screen_width: u32, screen_height: u32) -> [u32; 12] {
    let mut v = [0u32; 12];

    match edge {
        Edge::Top => {
            let top = if bar.y >= 0 {
                bar.y.saturating_add(bar.height as i32)
            } else {
                bar.height.min(i32::MAX as u32) as i32
            };
            v[2] = clamp_u32(top, screen_height);
            let (sx, ex) = span_start_end(bar.x, bar.width, screen_width);
            v[8] = sx;
            v[9] = ex;
        }
        Edge::Bottom => {
            v[3] = clamp_u32(screen_height as i32 - bar.y, screen_height);
            let (sx, ex) = span_start_end(bar.x, bar.width, screen_width);
            v[10] = sx;
            v[11] = ex;
        }
        Edge::Left => {
            v[0] = clamp_u32(bar.x.saturating_add(bar.width as i32), screen_width);
            let (sy, ey) = span_start_end(bar.y, bar.height, screen_height);
            v[4] = sy;
            v[5] = ey;
        }
        Edge::Right => {
            v[1] = clamp_u32(screen_width as i32 - bar.x, screen_width);
            let (sy, ey) = span_start_end(bar.y, bar.height, screen_height);
            v[6] = sy;
            v[7] = ey;
        }
    }

    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn top_bar_1920() {
        let bar = Rect {
            x: 0,
            y: 0,
            width: 1920,
            height: 32,
        };
        let v = strut_partial(Edge::Top, bar, 1920, 1080);
        assert_eq!(v[2], 32);
        assert_eq!(v[8], 0);
        assert_eq!(v[9], 1919);
        assert_eq!(v[0], 0);
        assert_eq!(v[3], 0);
    }

    #[test]
    fn bottom_bar() {
        let bar = Rect {
            x: 0,
            y: 1040,
            width: 1920,
            height: 40,
        };
        let v = strut_partial(Edge::Bottom, bar, 1920, 1080);
        assert_eq!(v[3], 40);
        assert_eq!(v[10], 0);
        assert_eq!(v[11], 1919);
    }

    #[test]
    fn left_bar() {
        let bar = Rect {
            x: 0,
            y: 0,
            width: 48,
            height: 1080,
        };
        let v = strut_partial(Edge::Left, bar, 1920, 1080);
        assert_eq!(v[0], 48);
        assert_eq!(v[4], 0);
        assert_eq!(v[5], 1079);
    }

    #[test]
    fn right_bar() {
        let bar = Rect {
            x: 1872,
            y: 0,
            width: 48,
            height: 1080,
        };
        let v = strut_partial(Edge::Right, bar, 1920, 1080);
        assert_eq!(v[1], 48);
        assert_eq!(v[6], 0);
        assert_eq!(v[7], 1079);
    }
}
