//! Built-in themes and color parsing.

/// RGBA color with channels from 0.0 to 1.0.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rgba {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Rgba {
    /// Parses `#RRGGBB` or `#RRGGBBAA` hex.
    pub fn from_hex(hex: &str) -> Option<Self> {
        let h = hex.strip_prefix('#')?;
        match h.len() {
            6 => {
                let r = u8::from_str_radix(&h[0..2], 16).ok()?;
                let g = u8::from_str_radix(&h[2..4], 16).ok()?;
                let b = u8::from_str_radix(&h[4..6], 16).ok()?;
                Some(Self::from_bytes(r, g, b, 255))
            }
            8 => {
                let r = u8::from_str_radix(&h[0..2], 16).ok()?;
                let g = u8::from_str_radix(&h[2..4], 16).ok()?;
                let b = u8::from_str_radix(&h[4..6], 16).ok()?;
                let a = u8::from_str_radix(&h[6..8], 16).ok()?;
                Some(Self::from_bytes(r, g, b, a))
            }
            _ => None,
        }
    }

    /// Builds from 8-bit channels.
    pub fn from_bytes(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self {
            r: f32::from(r) / 255.0,
            g: f32::from(g) / 255.0,
            b: f32::from(b) / 255.0,
            a: f32::from(a) / 255.0,
        }
    }
}

/// Visual theme for the bar and overlays.
#[derive(Debug, Clone, PartialEq)]
pub struct Theme {
    pub name: String,
    pub radius: u8,
    pub opacity: f32,
    pub glass: bool,
    pub font_size: u8,
    pub bar: Rgba,
    pub text: Rgba,
    pub muted: Rgba,
    pub accent: Rgba,
    pub urgent: Rgba,
    pub border: Rgba,
    pub hover: Rgba,
    pub input: Rgba,
    pub keyboard: Rgba,
    pub key: Rgba,
}

const BUILTIN_NAMES: &[&str] = &[
    "windows",
    "windows-dark",
    "windows-classic",
    "nord",
    "catppuccin",
    "gruvbox",
    "tokyo",
    "glass",
    "coffee",
];

/// Returns all built-in theme names.
pub fn builtin_names() -> &'static [&'static str] {
    BUILTIN_NAMES
}

const fn nibble(b: u8) -> u8 {
    match b {
        b'0'..=b'9' => b - b'0',
        b'a'..=b'f' => b - b'a' + 10,
        b'A'..=b'F' => b - b'A' + 10,
        _ => 0,
    }
}

pub(crate) fn hx(hex: &str) -> Rgba {
    let b = hex.as_bytes();
    let i = if b.first() == Some(&b'#') {
        1usize
    } else {
        0usize
    };
    let r = nibble(b[i]) * 16 + nibble(b[i + 1]);
    let g = nibble(b[i + 2]) * 16 + nibble(b[i + 3]);
    let bl = nibble(b[i + 4]) * 16 + nibble(b[i + 5]);
    Rgba::from_bytes(r, g, bl, 255)
}

/// Returns a built-in theme by name.
pub fn builtin(name: &str) -> Option<Theme> {
    Some(match name {
        "windows" => Theme {
            name: "windows".into(),
            radius: 6,
            opacity: 0.96,
            glass: false,
            font_size: 13,
            bar: hx("#F3F3F3"),
            text: hx("#1A1A1A"),
            muted: hx("#5C5C5C"),
            accent: hx("#0067C0"),
            urgent: hx("#C42B1C"),
            border: hx("#D6D6D6"),
            hover: hx("#E8E8E8"),
            input: hx("#FFFFFF"),
            keyboard: hx("#F7F7F7"),
            key: hx("#FFFFFF"),
        },
        "windows-dark" => Theme {
            name: "windows-dark".into(),
            radius: 6,
            opacity: 0.94,
            glass: false,
            font_size: 13,
            bar: hx("#202020"),
            text: hx("#F3F3F3"),
            muted: hx("#C6C6C6"),
            accent: hx("#4CC2FF"),
            urgent: hx("#FF6B5C"),
            border: hx("#3A3A3A"),
            hover: hx("#2E2E2E"),
            input: hx("#2A2A2A"),
            keyboard: hx("#1C1C1C"),
            key: hx("#2A2A2A"),
        },
        "windows-classic" => Theme {
            name: "windows-classic".into(),
            radius: 0,
            opacity: 1.0,
            glass: false,
            font_size: 12,
            bar: hx("#EFEFEF"),
            text: hx("#000000"),
            muted: hx("#404040"),
            accent: hx("#000080"),
            urgent: hx("#800000"),
            border: hx("#808080"),
            hover: hx("#D4D4D4"),
            input: hx("#FFFFFF"),
            keyboard: hx("#EFEFEF"),
            key: hx("#FFFFFF"),
        },
        "nord" => Theme {
            name: "nord".into(),
            radius: 8,
            opacity: 0.94,
            glass: false,
            font_size: 13,
            bar: hx("#2E3440"),
            text: hx("#ECEFF4"),
            muted: hx("#D8DEE9"),
            accent: hx("#88C0D0"),
            urgent: hx("#BF616A"),
            border: hx("#4C566A"),
            hover: hx("#3B4252"),
            input: hx("#3B4252"),
            keyboard: hx("#2E3440"),
            key: hx("#434C5E"),
        },
        "catppuccin" => Theme {
            name: "catppuccin".into(),
            radius: 10,
            opacity: 0.94,
            glass: false,
            font_size: 13,
            bar: hx("#1E1E2E"),
            text: hx("#CDD6F4"),
            muted: hx("#A6ADC8"),
            accent: hx("#89B4FA"),
            urgent: hx("#F38BA8"),
            border: hx("#45475A"),
            hover: hx("#313244"),
            input: hx("#313244"),
            keyboard: hx("#181825"),
            key: hx("#45475A"),
        },
        "gruvbox" => Theme {
            name: "gruvbox".into(),
            radius: 4,
            opacity: 0.96,
            glass: false,
            font_size: 13,
            bar: hx("#282828"),
            text: hx("#EBDBB2"),
            muted: hx("#A89984"),
            accent: hx("#83A598"),
            urgent: hx("#FB4934"),
            border: hx("#504945"),
            hover: hx("#3C3836"),
            input: hx("#3C3836"),
            keyboard: hx("#1D2021"),
            key: hx("#504945"),
        },
        "tokyo" => Theme {
            name: "tokyo".into(),
            radius: 8,
            opacity: 0.94,
            glass: false,
            font_size: 13,
            bar: hx("#1A1B26"),
            text: hx("#C0CAF5"),
            muted: hx("#9AA5CE"),
            accent: hx("#7AA2F7"),
            urgent: hx("#F7768E"),
            border: hx("#414868"),
            hover: hx("#24283B"),
            input: hx("#24283B"),
            keyboard: hx("#16161E"),
            key: hx("#414868"),
        },
        "glass" => Theme {
            name: "glass".into(),
            radius: 16,
            opacity: 0.55,
            glass: true,
            font_size: 13,
            bar: Rgba::from_bytes(30, 30, 40, 90),
            text: hx("#F0F0F0"),
            muted: hx("#B0B0B0"),
            accent: hx("#6EB5FF"),
            urgent: hx("#FF7A70"),
            border: Rgba::from_bytes(255, 255, 255, 60),
            hover: Rgba::from_bytes(255, 255, 255, 40),
            input: Rgba::from_bytes(20, 20, 30, 180),
            keyboard: Rgba::from_bytes(15, 15, 25, 200),
            key: Rgba::from_bytes(50, 50, 60, 160),
        },
        "coffee" => Theme {
            name: "coffee".into(),
            radius: 8,
            opacity: 0.92,
            glass: false,
            font_size: 13,
            bar: hx("#2C1810"),
            text: hx("#F5E6D3"),
            muted: hx("#C4A882"),
            accent: hx("#D4A574"),
            urgent: hx("#E85D4C"),
            border: hx("#4A3228"),
            hover: hx("#3D2518"),
            input: hx("#3D2518"),
            keyboard: hx("#1F120C"),
            key: hx("#4A3228"),
        },
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_radius() {
        let t = builtin("windows").unwrap();
        assert_eq!(t.radius, 6);
    }

    #[test]
    fn windows_classic_radius() {
        let t = builtin("windows-classic").unwrap();
        assert_eq!(t.radius, 0);
    }

    #[test]
    fn glass_theme() {
        let t = builtin("glass").unwrap();
        assert!(t.glass);
        assert!(t.opacity < 0.7);
    }

    #[test]
    fn unknown_builtin() {
        assert!(builtin("not-a-theme").is_none());
    }
}
