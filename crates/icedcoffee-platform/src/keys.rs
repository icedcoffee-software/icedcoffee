//! Maps characters and key names to X keycodes (Linux evdev code plus eight).

/// One key press with optional shift.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stroke {
    /// X keycode.
    pub keycode: u8,
    /// Whether shift is held.
    pub shift: bool,
}

const EV_EXTRA: u8 = 8;

fn kc(evdev: u8) -> u8 {
    evdev + EV_EXTRA
}

/// Maps a US-keyboard typable ASCII character to a stroke.
pub fn stroke_char(ch: char) -> Option<Stroke> {
    match ch {
        'a' => Some(Stroke {
            keycode: kc(30),
            shift: false,
        }),
        'b' => Some(Stroke {
            keycode: kc(48),
            shift: false,
        }),
        'c' => Some(Stroke {
            keycode: kc(46),
            shift: false,
        }),
        'd' => Some(Stroke {
            keycode: kc(32),
            shift: false,
        }),
        'e' => Some(Stroke {
            keycode: kc(18),
            shift: false,
        }),
        'f' => Some(Stroke {
            keycode: kc(33),
            shift: false,
        }),
        'g' => Some(Stroke {
            keycode: kc(34),
            shift: false,
        }),
        'h' => Some(Stroke {
            keycode: kc(35),
            shift: false,
        }),
        'i' => Some(Stroke {
            keycode: kc(23),
            shift: false,
        }),
        'j' => Some(Stroke {
            keycode: kc(36),
            shift: false,
        }),
        'k' => Some(Stroke {
            keycode: kc(37),
            shift: false,
        }),
        'l' => Some(Stroke {
            keycode: kc(38),
            shift: false,
        }),
        'm' => Some(Stroke {
            keycode: kc(50),
            shift: false,
        }),
        'n' => Some(Stroke {
            keycode: kc(49),
            shift: false,
        }),
        'o' => Some(Stroke {
            keycode: kc(24),
            shift: false,
        }),
        'p' => Some(Stroke {
            keycode: kc(25),
            shift: false,
        }),
        'q' => Some(Stroke {
            keycode: kc(16),
            shift: false,
        }),
        'r' => Some(Stroke {
            keycode: kc(19),
            shift: false,
        }),
        's' => Some(Stroke {
            keycode: kc(31),
            shift: false,
        }),
        't' => Some(Stroke {
            keycode: kc(20),
            shift: false,
        }),
        'u' => Some(Stroke {
            keycode: kc(22),
            shift: false,
        }),
        'v' => Some(Stroke {
            keycode: kc(47),
            shift: false,
        }),
        'w' => Some(Stroke {
            keycode: kc(17),
            shift: false,
        }),
        'x' => Some(Stroke {
            keycode: kc(45),
            shift: false,
        }),
        'y' => Some(Stroke {
            keycode: kc(21),
            shift: false,
        }),
        'z' => Some(Stroke {
            keycode: kc(44),
            shift: false,
        }),
        'A' => Some(Stroke {
            keycode: kc(30),
            shift: true,
        }),
        'B' => Some(Stroke {
            keycode: kc(48),
            shift: true,
        }),
        'C' => Some(Stroke {
            keycode: kc(46),
            shift: true,
        }),
        'D' => Some(Stroke {
            keycode: kc(32),
            shift: true,
        }),
        'E' => Some(Stroke {
            keycode: kc(18),
            shift: true,
        }),
        'F' => Some(Stroke {
            keycode: kc(33),
            shift: true,
        }),
        'G' => Some(Stroke {
            keycode: kc(34),
            shift: true,
        }),
        'H' => Some(Stroke {
            keycode: kc(35),
            shift: true,
        }),
        'I' => Some(Stroke {
            keycode: kc(23),
            shift: true,
        }),
        'J' => Some(Stroke {
            keycode: kc(36),
            shift: true,
        }),
        'K' => Some(Stroke {
            keycode: kc(37),
            shift: true,
        }),
        'L' => Some(Stroke {
            keycode: kc(38),
            shift: true,
        }),
        'M' => Some(Stroke {
            keycode: kc(50),
            shift: true,
        }),
        'N' => Some(Stroke {
            keycode: kc(49),
            shift: true,
        }),
        'O' => Some(Stroke {
            keycode: kc(24),
            shift: true,
        }),
        'P' => Some(Stroke {
            keycode: kc(25),
            shift: true,
        }),
        'Q' => Some(Stroke {
            keycode: kc(16),
            shift: true,
        }),
        'R' => Some(Stroke {
            keycode: kc(19),
            shift: true,
        }),
        'S' => Some(Stroke {
            keycode: kc(31),
            shift: true,
        }),
        'T' => Some(Stroke {
            keycode: kc(20),
            shift: true,
        }),
        'U' => Some(Stroke {
            keycode: kc(22),
            shift: true,
        }),
        'V' => Some(Stroke {
            keycode: kc(47),
            shift: true,
        }),
        'W' => Some(Stroke {
            keycode: kc(17),
            shift: true,
        }),
        'X' => Some(Stroke {
            keycode: kc(45),
            shift: true,
        }),
        'Y' => Some(Stroke {
            keycode: kc(21),
            shift: true,
        }),
        'Z' => Some(Stroke {
            keycode: kc(44),
            shift: true,
        }),
        '0' => Some(Stroke {
            keycode: kc(11),
            shift: false,
        }),
        '1' => Some(Stroke {
            keycode: kc(2),
            shift: false,
        }),
        '2' => Some(Stroke {
            keycode: kc(3),
            shift: false,
        }),
        '3' => Some(Stroke {
            keycode: kc(4),
            shift: false,
        }),
        '4' => Some(Stroke {
            keycode: kc(5),
            shift: false,
        }),
        '5' => Some(Stroke {
            keycode: kc(6),
            shift: false,
        }),
        '6' => Some(Stroke {
            keycode: kc(7),
            shift: false,
        }),
        '7' => Some(Stroke {
            keycode: kc(8),
            shift: false,
        }),
        '8' => Some(Stroke {
            keycode: kc(9),
            shift: false,
        }),
        '9' => Some(Stroke {
            keycode: kc(10),
            shift: false,
        }),
        '!' => Some(Stroke {
            keycode: kc(2),
            shift: true,
        }),
        '@' => Some(Stroke {
            keycode: kc(3),
            shift: true,
        }),
        '#' => Some(Stroke {
            keycode: kc(4),
            shift: true,
        }),
        '$' => Some(Stroke {
            keycode: kc(5),
            shift: true,
        }),
        '%' => Some(Stroke {
            keycode: kc(6),
            shift: true,
        }),
        '^' => Some(Stroke {
            keycode: kc(7),
            shift: true,
        }),
        '&' => Some(Stroke {
            keycode: kc(8),
            shift: true,
        }),
        '*' => Some(Stroke {
            keycode: kc(9),
            shift: true,
        }),
        '(' => Some(Stroke {
            keycode: kc(10),
            shift: true,
        }),
        ')' => Some(Stroke {
            keycode: kc(11),
            shift: true,
        }),
        ' ' => Some(Stroke {
            keycode: kc(57),
            shift: false,
        }),
        '`' => Some(Stroke {
            keycode: kc(41),
            shift: false,
        }),
        '~' => Some(Stroke {
            keycode: kc(41),
            shift: true,
        }),
        '-' => Some(Stroke {
            keycode: kc(12),
            shift: false,
        }),
        '_' => Some(Stroke {
            keycode: kc(12),
            shift: true,
        }),
        '=' => Some(Stroke {
            keycode: kc(13),
            shift: false,
        }),
        '+' => Some(Stroke {
            keycode: kc(13),
            shift: true,
        }),
        '[' => Some(Stroke {
            keycode: kc(26),
            shift: false,
        }),
        '{' => Some(Stroke {
            keycode: kc(26),
            shift: true,
        }),
        ']' => Some(Stroke {
            keycode: kc(27),
            shift: false,
        }),
        '}' => Some(Stroke {
            keycode: kc(27),
            shift: true,
        }),
        '\\' => Some(Stroke {
            keycode: kc(43),
            shift: false,
        }),
        '|' => Some(Stroke {
            keycode: kc(43),
            shift: true,
        }),
        ';' => Some(Stroke {
            keycode: kc(39),
            shift: false,
        }),
        ':' => Some(Stroke {
            keycode: kc(39),
            shift: true,
        }),
        '\'' => Some(Stroke {
            keycode: kc(40),
            shift: false,
        }),
        '"' => Some(Stroke {
            keycode: kc(40),
            shift: true,
        }),
        ',' => Some(Stroke {
            keycode: kc(51),
            shift: false,
        }),
        '<' => Some(Stroke {
            keycode: kc(51),
            shift: true,
        }),
        '.' => Some(Stroke {
            keycode: kc(52),
            shift: false,
        }),
        '>' => Some(Stroke {
            keycode: kc(52),
            shift: true,
        }),
        '/' => Some(Stroke {
            keycode: kc(53),
            shift: false,
        }),
        '?' => Some(Stroke {
            keycode: kc(53),
            shift: true,
        }),
        _ => None,
    }
}

/// Maps a logical key name to a stroke for injection.
pub fn stroke_named(name: &str) -> Option<Stroke> {
    match name {
        "backspace" => Some(Stroke {
            keycode: kc(14),
            shift: false,
        }),
        "enter" | "return" => Some(Stroke {
            keycode: kc(28),
            shift: false,
        }),
        "left" => Some(Stroke {
            keycode: kc(105),
            shift: false,
        }),
        "right" => Some(Stroke {
            keycode: kc(106),
            shift: false,
        }),
        "space" => Some(Stroke {
            keycode: kc(57),
            shift: false,
        }),
        "hide" | "shift" | "symbols" => None,
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stroke_char_required_examples() {
        assert_eq!(
            stroke_char('a'),
            Some(Stroke {
                keycode: 38,
                shift: false
            })
        );
        assert_eq!(
            stroke_char('A'),
            Some(Stroke {
                keycode: 38,
                shift: true
            })
        );
        assert_eq!(
            stroke_char('1'),
            Some(Stroke {
                keycode: 10,
                shift: false
            })
        );
        assert_eq!(
            stroke_char('!'),
            Some(Stroke {
                keycode: 10,
                shift: true
            })
        );
        assert_eq!(
            stroke_char(' '),
            Some(Stroke {
                keycode: 65,
                shift: false
            })
        );
    }

    #[test]
    fn stroke_named_keys() {
        assert_eq!(stroke_named("backspace").map(|s| s.keycode), Some(22));
        assert_eq!(stroke_named("enter").map(|s| s.keycode), Some(36));
        assert_eq!(stroke_named("left").map(|s| s.keycode), Some(113));
        assert_eq!(stroke_named("right").map(|s| s.keycode), Some(114));
        assert_eq!(stroke_named("space").map(|s| s.keycode), Some(65));
        assert!(stroke_named("hide").is_none());
        assert!(stroke_named("shift").is_none());
        assert!(stroke_named("symbols").is_none());
    }
}
