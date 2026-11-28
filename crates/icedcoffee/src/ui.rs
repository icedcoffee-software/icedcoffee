//! iced styling helpers.

use iced::widget::button::{self, Status};
use iced::widget::{container, text};
use iced::{Background, Border, Color, Shadow, Theme as IcedTheme, border::Radius};
use icedcoffee_core::{Item, ItemKind, bar_thickness, pad};
use icedcoffee_core::{Rgba, Theme};

/// Maps a core color with theme opacity.
pub fn color(c: &Rgba, opacity: f32) -> Color {
    Color::from_rgba(c.r, c.g, c.b, c.a * opacity)
}

/// Bar button style for a bar item.
pub fn bar_button(theme: &Theme, item: &Item) -> button::Style {
    bar_button_for(theme, item, Status::Active)
}

/// Button style for a bar item and interaction status.
pub fn bar_button_for(theme: &Theme, item: &Item, status: Status) -> button::Style {
    let mut bg = color(&theme.bar, theme.opacity);
    let mut fg = color(&theme.text, 1.0);
    if item.active {
        bg = color(&theme.accent, theme.opacity);
        fg = color(&theme.text, 1.0);
    }
    if item.urgent {
        fg = color(&theme.urgent, 1.0);
    }
    if matches!(status, Status::Pressed) {
        bg = color(&theme.hover, theme.opacity);
    }
    let border = if theme.glass {
        Border {
            color: color(&theme.border, theme.opacity),
            width: 1.0,
            radius: Radius::from(f32::from(theme.radius)),
        }
    } else {
        Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: Radius::from(f32::from(theme.radius)),
        }
    };
    button::Style {
        background: Some(Background::Color(bg)),
        text_color: fg,
        border,
        shadow: Shadow::default(),
        snap: true,
    }
}

/// Background style for panels.
pub fn panel_style(theme: &Theme) -> impl Fn(&IcedTheme) -> container::Style + '_ {
    move |_| container::Style {
        background: Some(Background::Color(color(&theme.input, theme.opacity))),
        border: Border {
            color: color(&theme.border, theme.opacity),
            width: if theme.glass { 1.0 } else { 0.0 },
            radius: Radius::from(f32::from(theme.radius)),
        },
        ..container::Style::default()
    }
}

/// Minimum bar button height in pixels.
pub fn item_height(theme: &Theme, touch: bool, min_target: u16) -> f32 {
    let base = f32::from(pad(touch)) + f32::from(theme.font_size);
    if touch {
        base.max(f32::from(min_target))
    } else {
        base
    }
}

/// Renders one bar item label.
pub fn item_label(item: &Item, theme: &Theme) -> text::Text<'static> {
    let t = if item.label.is_empty() && matches!(item.kind, ItemKind::Workspace { .. }) {
        " ".to_string()
    } else {
        item.label.clone()
    };
    text(t).size(f32::from(theme.font_size))
}

/// Index of a stacked notice in window coordinates.
pub fn notice_row(y: i32, bar_h: i32, row_h: i32, count: usize) -> Option<usize> {
    if count == 0 || row_h <= 0 || y < bar_h {
        return None;
    }
    let idx = usize::try_from((y - bar_h) / row_h).ok()?;
    if idx < count { Some(idx) } else { None }
}
/// Effective thickness including the optional keyboard panel.
pub fn total_window_height(cfg: &icedcoffee_core::Config, touch: bool, keyboard_open: bool) -> u32 {
    let bar = u32::from(bar_thickness(
        cfg.bar.thickness,
        touch,
        cfg.input.min_target,
    ));
    if keyboard_open && cfg.keyboard.enabled {
        bar.saturating_add(u32::from(cfg.keyboard.height))
    } else {
        bar
    }
}
