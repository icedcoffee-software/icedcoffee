//! On-screen keyboard layouts and text editing.

use crate::config::KeyboardLayout;

/// Keyboard layer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layer {
    /// Letter keys.
    Letters,
    /// Symbol and digit keys.
    Symbols,
}

/// Logical key identity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyId {
    /// Inserts a character.
    Char(char),
    /// Deletes before the cursor.
    Backspace,
    /// Submits the field.
    Enter,
    /// Toggles shift.
    Shift,
    /// Switches to the symbols layer.
    Symbols,
    /// Switches to the letters layer.
    Letters,
    /// Inserts a space.
    Space,
    /// Hides the keyboard.
    Hide,
    /// Moves cursor left.
    Left,
    /// Moves cursor right.
    Right,
}

/// One key in the layout grid.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Key {
    pub id: KeyId,
    pub label: String,
    pub flex: u16,
}

/// On-screen keyboard state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Keyboard {
    layout: KeyboardLayout,
    layer: Layer,
    shift: bool,
}

/// Result of pressing a key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyEffect {
    /// Text or cursor changed.
    TextChanged,
    /// Enter was pressed.
    Submit,
    /// Hide key was pressed.
    Hide,
    /// Layer or shift changed.
    LayerChanged,
}

const MAX_TEXT_BYTES: usize = 4096;

impl Keyboard {
    /// Creates a keyboard for `layout` on the letters layer.
    pub fn new(layout: KeyboardLayout) -> Self {
        Self {
            layout,
            layer: Layer::Letters,
            shift: false,
        }
    }

    fn letter_rows(&self) -> Vec<Vec<Key>> {
        let top: &[char] = match self.layout {
            KeyboardLayout::Qwerty => &['q', 'w', 'e', 'r', 't', 'y', 'u', 'i', 'o', 'p'],
            KeyboardLayout::Azerty => &['a', 'z', 'e', 'r', 't', 'y', 'u', 'i', 'o', 'p'],
            KeyboardLayout::Dvorak => &['\'', ',', '.', 'p', 'y', 'f', 'g', 'c', 'r', 'l'],
        };
        let mid: &[char] = match self.layout {
            KeyboardLayout::Qwerty => &['a', 's', 'd', 'f', 'g', 'h', 'j', 'k', 'l'],
            KeyboardLayout::Azerty => &['q', 's', 'd', 'f', 'g', 'h', 'j', 'k', 'm'],
            KeyboardLayout::Dvorak => &['a', 'o', 'e', 'u', 'i', 'd', 'h', 't', 'n', 's'],
        };
        let bot: &[char] = match self.layout {
            KeyboardLayout::Qwerty => &['z', 'x', 'c', 'v', 'b', 'n', 'm'],
            KeyboardLayout::Azerty => &['w', 'x', 'c', 'v', 'b', 'n'],
            KeyboardLayout::Dvorak => &[';', 'q', 'j', 'k', 'x', 'b', 'm', 'w', 'v', 'z'],
        };
        let shift_label = if self.shift { "^" } else { "Shift" };
        let row_top = top.iter().map(|&c| self.char_key(c)).collect::<Vec<_>>();
        let row_mid = mid.iter().map(|&c| self.char_key(c)).collect::<Vec<_>>();
        let mut row_bot: Vec<Key> = vec![Key {
            id: KeyId::Shift,
            label: shift_label.into(),
            flex: 2,
        }];
        row_bot.extend(bot.iter().map(|&c| self.char_key(c)));
        row_bot.push(Key {
            id: KeyId::Backspace,
            label: "Bksp".into(),
            flex: 2,
        });
        vec![row_top, row_mid, row_bot]
    }

    fn char_key(&self, c: char) -> Key {
        let label = if self.shift && c.is_ascii_alphabetic() {
            c.to_ascii_uppercase().to_string()
        } else {
            c.to_string()
        };
        Key {
            id: KeyId::Char(c),
            label,
            flex: 1,
        }
    }

    fn symbol_rows(&self) -> Vec<Vec<Key>> {
        let row1 = "1234567890"
            .chars()
            .map(|c| Key {
                id: KeyId::Char(c),
                label: c.to_string(),
                flex: 1,
            })
            .collect::<Vec<_>>();
        let row2 = "-_=+[]{}#\\|"
            .chars()
            .map(|c| Key {
                id: KeyId::Char(c),
                label: c.to_string(),
                flex: 1,
            })
            .collect::<Vec<_>>();
        let row3 = vec![
            Key {
                id: KeyId::Letters,
                label: "ABC".into(),
                flex: 2,
            },
            Key {
                id: KeyId::Char('@'),
                label: "@".into(),
                flex: 1,
            },
            Key {
                id: KeyId::Char('.'),
                label: ".".into(),
                flex: 1,
            },
            Key {
                id: KeyId::Backspace,
                label: "Bksp".into(),
                flex: 2,
            },
        ];
        vec![row1, row2, row3]
    }

    fn control_row(&self) -> Vec<Key> {
        vec![
            Key {
                id: KeyId::Symbols,
                label: "&123".into(),
                flex: 1,
            },
            Key {
                id: KeyId::Space,
                label: " ".into(),
                flex: 4,
            },
            Key {
                id: KeyId::Enter,
                label: "Enter".into(),
                flex: 1,
            },
            Key {
                id: KeyId::Hide,
                label: "Hide".into(),
                flex: 1,
            },
        ]
    }

    /// Returns keyboard rows for rendering.
    pub fn rows(&self) -> Vec<Vec<Key>> {
        let mut rows = match self.layer {
            Layer::Letters => self.letter_rows(),
            Layer::Symbols => self.symbol_rows(),
        };
        rows.push(self.control_row());
        rows
    }

    fn clamp_cursor(text: &str, cursor: usize) -> usize {
        if cursor > text.len() {
            return text.len();
        }
        if text.is_char_boundary(cursor) {
            cursor
        } else {
            let mut i = cursor;
            while i > 0 && !text.is_char_boundary(i) {
                i -= 1;
            }
            i
        }
    }

    fn can_insert(text: &str, ch: char) -> bool {
        let mut scratch = text.to_string();
        scratch.insert(Self::clamp_cursor(&scratch, scratch.len()), ch);
        scratch.len() <= MAX_TEXT_BYTES
    }

    /// Applies `id` to `text` at `cursor`.
    pub fn press(&mut self, id: KeyId, text: &mut String, cursor: &mut usize) -> KeyEffect {
        *cursor = Self::clamp_cursor(text, *cursor);
        match id {
            KeyId::Char(c) => {
                let insert = if self.shift && c.is_ascii_alphabetic() {
                    c.to_ascii_uppercase()
                } else {
                    c
                };
                if !Self::can_insert(text, insert) {
                    return KeyEffect::TextChanged;
                }
                text.insert(*cursor, insert);
                *cursor += insert.len_utf8();
                if self.shift && c.is_ascii_alphabetic() {
                    self.shift = false;
                }
                KeyEffect::TextChanged
            }
            KeyId::Backspace => {
                if *cursor == 0 {
                    return KeyEffect::TextChanged;
                }
                let prev = text[..*cursor]
                    .char_indices()
                    .next_back()
                    .map(|(i, _)| i)
                    .unwrap_or(0);
                text.replace_range(prev..*cursor, "");
                *cursor = prev;
                KeyEffect::TextChanged
            }
            KeyId::Left => {
                if *cursor > 0 {
                    let new = text[..*cursor]
                        .char_indices()
                        .next_back()
                        .map(|(i, _)| i)
                        .unwrap_or(0);
                    *cursor = new;
                }
                KeyEffect::TextChanged
            }
            KeyId::Right => {
                if *cursor < text.len() {
                    let rest = &text[*cursor..];
                    let adv = rest.chars().next().map(|c| c.len_utf8()).unwrap_or(0);
                    *cursor += adv;
                }
                KeyEffect::TextChanged
            }
            KeyId::Space => {
                if Self::can_insert(text, ' ') {
                    text.insert(*cursor, ' ');
                    *cursor += 1;
                }
                KeyEffect::TextChanged
            }
            KeyId::Enter => KeyEffect::Submit,
            KeyId::Hide => KeyEffect::Hide,
            KeyId::Shift => {
                self.shift = !self.shift;
                KeyEffect::LayerChanged
            }
            KeyId::Symbols => {
                self.layer = Layer::Symbols;
                self.shift = false;
                KeyEffect::LayerChanged
            }
            KeyId::Letters => {
                self.layer = Layer::Letters;
                self.shift = false;
                KeyEffect::LayerChanged
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unicode_insert_backspace() {
        let mut kb = Keyboard::new(KeyboardLayout::Qwerty);
        let mut text = String::new();
        let mut cur = 0;
        let e = '\u{00e9}';
        kb.press(KeyId::Char(e), &mut text, &mut cur);
        assert_eq!(text, "\u{00e9}");
        kb.press(KeyId::Backspace, &mut text, &mut cur);
        assert!(text.is_empty());
    }

    #[test]
    fn shift_one_shot() {
        let mut kb = Keyboard::new(KeyboardLayout::Qwerty);
        kb.shift = true;
        let mut text = String::new();
        let mut cur = 0;
        kb.press(KeyId::Char('a'), &mut text, &mut cur);
        assert_eq!(text, "A");
        assert!(!kb.shift);
    }

    #[test]
    fn layer_switch() {
        let mut kb = Keyboard::new(KeyboardLayout::Qwerty);
        let mut text = String::new();
        let mut cur = 0;
        let eff = kb.press(KeyId::Symbols, &mut text, &mut cur);
        assert_eq!(eff, KeyEffect::LayerChanged);
        assert_eq!(kb.layer, Layer::Symbols);
    }

    #[test]
    fn max_length() {
        let mut kb = Keyboard::new(KeyboardLayout::Qwerty);
        let mut text = "a".repeat(4096);
        let mut cur = text.len();
        kb.press(KeyId::Char('b'), &mut text, &mut cur);
        assert_eq!(text.len(), 4096);
    }
}
