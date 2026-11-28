//! EWMH atom names and property parsing.

/// Atom name for `_NET_WM_WINDOW_TYPE`.
pub const ATOM_WINDOW_TYPE: &str = "_NET_WM_WINDOW_TYPE";
/// Atom name for `_NET_WM_WINDOW_TYPE_DOCK`.
pub const ATOM_WINDOW_TYPE_DOCK: &str = "_NET_WM_WINDOW_TYPE_DOCK";
/// Atom name for `_NET_WM_STRUT`.
pub const ATOM_STRUT: &str = "_NET_WM_STRUT";
/// Atom name for `_NET_WM_STRUT_PARTIAL`.
pub const ATOM_STRUT_PARTIAL: &str = "_NET_WM_STRUT_PARTIAL";
/// Atom name for `_NET_WM_STATE`.
pub const ATOM_STATE: &str = "_NET_WM_STATE";
/// Atom name for `_NET_WM_STATE_ABOVE`.
pub const ATOM_STATE_ABOVE: &str = "_NET_WM_STATE_ABOVE";
/// Atom name for `_NET_WM_NAME`.
pub const ATOM_NAME: &str = "_NET_WM_NAME";
/// Atom name for `_NET_ACTIVE_WINDOW`.
pub const ATOM_ACTIVE: &str = "_NET_ACTIVE_WINDOW";
/// ICCCM class string for icedcoffee windows.
pub const WINDOW_CLASS: &str = "icedcoffee";

/// Parses a single little-endian `CARDINAL` (four bytes).
pub fn parse_cardinal(bytes: &[u8]) -> Option<u32> {
    if bytes.len() != 4 {
        return None;
    }
    Some(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

/// Parses a sequence of little-endian `CARDINAL` values.
pub fn parse_cardinals(bytes: &[u8]) -> Option<Vec<u32>> {
    if !bytes.len().is_multiple_of(4) {
        return None;
    }
    let (chunks, _) = bytes.as_chunks::<4>();
    Some(chunks.iter().copied().map(u32::from_le_bytes).collect())
}

/// Parses a NUL-separated UTF-8 string list.
///
/// Invalid UTF-8 in a segment is replaced using lossy decoding per segment.
/// A trailing empty segment after the final NUL is dropped.
pub fn parse_utf8_list(bytes: &[u8]) -> Vec<String> {
    if bytes.is_empty() {
        return Vec::new();
    }
    let mut parts: Vec<String> = bytes
        .split(|&b| b == 0)
        .map(|segment| String::from_utf8_lossy(segment).into_owned())
        .collect();
    if parts.len() > 1 && parts.last().is_some_and(String::is_empty) {
        parts.pop();
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utf8_list_two_items() {
        let bytes = b"web\0mail\0";
        assert_eq!(
            parse_utf8_list(bytes),
            vec!["web".to_owned(), "mail".to_owned()]
        );
    }

    #[test]
    fn cardinal_one() {
        let bytes = 1u32.to_le_bytes();
        assert_eq!(parse_cardinal(&bytes), Some(1));
    }

    #[test]
    fn cardinal_wrong_length() {
        assert_eq!(parse_cardinal(&[0, 1, 2]), None);
    }

    #[test]
    fn cardinals_multiple() {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&1u32.to_le_bytes());
        bytes.extend_from_slice(&2u32.to_le_bytes());
        assert_eq!(parse_cardinals(&bytes), Some(vec![1, 2]));
    }
}
