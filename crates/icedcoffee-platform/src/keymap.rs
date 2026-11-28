//! Minimal virtual keyboard keymap text.

/// Returns a small static XKB keymap suitable for a Wayland virtual keyboard.
pub fn virtual_keymap() -> &'static str {
    "xkb_keymap {
  xkb_keycodes \"(evdev+mwext+xkb)\" { include \"evdev+aliases(qwerty)\" };
  xkb_types \"(complete)\" { include \"complete\" };
  xkb_compat \"(complete)\" { include \"complete\" };
  xkb_symbols \"us\" { include \"us\" };
  xkb_geometry \"(pc)\" { include \"pc\" };
};"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn virtual_keymap_shape() {
        let text = virtual_keymap();
        assert!(text.starts_with("xkb_keymap"));
        assert!(text.contains("xkb_symbols"));
    }
}
