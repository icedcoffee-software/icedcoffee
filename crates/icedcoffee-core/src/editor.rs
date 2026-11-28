//! Theme editor draft values.

use thiserror::Error;

use crate::theme::{Rgba, Theme};

/// Editable theme slot for color replacement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorSlot {
    /// Bar background.
    Bar,
    /// Primary text.
    Text,
    /// Muted text.
    Muted,
    /// Accent color.
    Accent,
    /// Urgent color.
    Urgent,
    /// Border color.
    Border,
    /// Hover color.
    Hover,
    /// Input field background.
    Input,
    /// Keyboard panel background.
    Keyboard,
    /// Key face color.
    Key,
}

#[derive(Debug, serde::Deserialize)]
struct ThemeFile {
    name: String,
    radius: u8,
    opacity: f32,
    glass: bool,
    font_size: u8,
    colors: ThemeColors,
}

#[derive(Debug, serde::Deserialize)]
struct ThemeColors {
    bar: String,
    text: String,
    muted: String,
    accent: String,
    urgent: String,
    border: String,
    hover: String,
    input: String,
    keyboard: String,
    key: String,
}

/// Theme edit failure.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum EditorError {
    /// Value outside allowed range.
    #[error("out of range")]
    OutOfRange,
    /// Hex color invalid.
    #[error("invalid hex")]
    InvalidHex,
    /// Name pattern invalid.
    #[error("invalid name")]
    InvalidName,
}

/// Mutable theme being edited.
#[derive(Debug, Clone, PartialEq)]
pub struct ThemeDraft {
    inner: Theme,
}

impl ThemeDraft {
    /// Builds a draft from an existing theme.
    pub fn from_theme(theme: &Theme) -> Self {
        Self {
            inner: theme.clone(),
        }
    }

    /// Returns the theme being edited.
    pub fn theme(&self) -> &Theme {
        &self.inner
    }

    /// Loads a draft from the TOML written by `to_toml`.
    pub fn from_toml(text: &str) -> Result<Self, EditorError> {
        if text.len() > 65_536 {
            return Err(EditorError::OutOfRange);
        }
        let file: ThemeFile = toml::from_str(text).map_err(|_| EditorError::InvalidName)?;
        let Some(base) = crate::theme::builtin("windows") else {
            return Err(EditorError::InvalidName);
        };
        let mut draft = Self::from_theme(&base);
        draft.set_name(&file.name)?;
        draft.set_radius(file.radius)?;
        draft.set_opacity(file.opacity)?;
        draft.set_glass(file.glass);
        draft.set_font_size(file.font_size)?;
        draft.set_hex(ColorSlot::Bar, &file.colors.bar)?;
        draft.set_hex(ColorSlot::Text, &file.colors.text)?;
        draft.set_hex(ColorSlot::Muted, &file.colors.muted)?;
        draft.set_hex(ColorSlot::Accent, &file.colors.accent)?;
        draft.set_hex(ColorSlot::Urgent, &file.colors.urgent)?;
        draft.set_hex(ColorSlot::Border, &file.colors.border)?;
        draft.set_hex(ColorSlot::Hover, &file.colors.hover)?;
        draft.set_hex(ColorSlot::Input, &file.colors.input)?;
        draft.set_hex(ColorSlot::Keyboard, &file.colors.keyboard)?;
        draft.set_hex(ColorSlot::Key, &file.colors.key)?;
        Ok(draft)
    }

    /// Sets a color from hex.
    pub fn set_hex(&mut self, slot: ColorSlot, hex: &str) -> Result<(), EditorError> {
        let c = Rgba::from_hex(hex).ok_or(EditorError::InvalidHex)?;
        match slot {
            ColorSlot::Bar => self.inner.bar = c,
            ColorSlot::Text => self.inner.text = c,
            ColorSlot::Muted => self.inner.muted = c,
            ColorSlot::Accent => self.inner.accent = c,
            ColorSlot::Urgent => self.inner.urgent = c,
            ColorSlot::Border => self.inner.border = c,
            ColorSlot::Hover => self.inner.hover = c,
            ColorSlot::Input => self.inner.input = c,
            ColorSlot::Keyboard => self.inner.keyboard = c,
            ColorSlot::Key => self.inner.key = c,
        }
        Ok(())
    }

    /// Sets corner radius.
    pub fn set_radius(&mut self, radius: u8) -> Result<(), EditorError> {
        if radius > 32 {
            return Err(EditorError::OutOfRange);
        }
        self.inner.radius = radius;
        Ok(())
    }

    /// Sets global opacity.
    pub fn set_opacity(&mut self, opacity: f32) -> Result<(), EditorError> {
        if !(0.15..=1.0).contains(&opacity) {
            return Err(EditorError::OutOfRange);
        }
        self.inner.opacity = opacity;
        Ok(())
    }

    /// Sets glass effect flag.
    pub fn set_glass(&mut self, glass: bool) {
        self.inner.glass = glass;
    }

    /// Sets base font size.
    pub fn set_font_size(&mut self, size: u8) -> Result<(), EditorError> {
        if !(10..=32).contains(&size) {
            return Err(EditorError::OutOfRange);
        }
        self.inner.font_size = size;
        Ok(())
    }

    /// Sets theme name.
    pub fn set_name(&mut self, name: &str) -> Result<(), EditorError> {
        if name.is_empty() || name.len() > 32 {
            return Err(EditorError::InvalidName);
        }
        if !name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        {
            return Err(EditorError::InvalidName);
        }
        self.inner.name = name.to_string();
        Ok(())
    }

    fn rgba_hex(c: Rgba) -> String {
        let r = (c.r * 255.0).round() as u8;
        let g = (c.g * 255.0).round() as u8;
        let b = (c.b * 255.0).round() as u8;
        let a = (c.a * 255.0).round() as u8;
        if a == 255 {
            format!("#{:02X}{:02X}{:02X}", r, g, b)
        } else {
            format!("#{:02X}{:02X}{:02X}{:02X}", r, g, b, a)
        }
    }

    /// Serializes the draft to theme TOML.
    pub fn to_toml(&self) -> String {
        format!(
            r#"name = "{}"
radius = {}
opacity = {}
glass = {}
font_size = {}

[colors]
bar = "{}"
text = "{}"
muted = "{}"
accent = "{}"
urgent = "{}"
border = "{}"
hover = "{}"
input = "{}"
keyboard = "{}"
key = "{}"
"#,
            self.inner.name,
            self.inner.radius,
            self.inner.opacity,
            self.inner.glass,
            self.inner.font_size,
            Self::rgba_hex(self.inner.bar),
            Self::rgba_hex(self.inner.text),
            Self::rgba_hex(self.inner.muted),
            Self::rgba_hex(self.inner.accent),
            Self::rgba_hex(self.inner.urgent),
            Self::rgba_hex(self.inner.border),
            Self::rgba_hex(self.inner.hover),
            Self::rgba_hex(self.inner.input),
            Self::rgba_hex(self.inner.keyboard),
            Self::rgba_hex(self.inner.key),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::builtin;

    #[test]
    fn round_trip_draft() {
        let t = builtin("nord").unwrap();
        let draft = ThemeDraft::from_theme(&t);
        let text = draft.to_toml();
        assert!(text.contains("name = \"nord\""));
        let loaded = ThemeDraft::from_toml(&text).expect("theme toml");
        assert_eq!(loaded.theme().name, "nord");
        assert_eq!(loaded.theme().radius, t.radius);
    }

    #[test]
    fn reject_bad_radius() {
        let t = builtin("windows").unwrap();
        let mut d = ThemeDraft::from_theme(&t);
        assert_eq!(d.set_radius(40), Err(EditorError::OutOfRange));
    }
}
