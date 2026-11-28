//! Session detection and protocol parsers for X11 and Wayland.
//!
//! Nothing in this crate connects to a display during tests.

mod ewmh;
mod geom;
mod hyprland;
mod keymap;
mod keys;
mod session;
mod strut;
mod touchdev;

pub use ewmh::{
    ATOM_ACTIVE, ATOM_NAME, ATOM_STATE, ATOM_STATE_ABOVE, ATOM_STRUT, ATOM_STRUT_PARTIAL,
    ATOM_WINDOW_TYPE, ATOM_WINDOW_TYPE_DOCK, WINDOW_CLASS, parse_cardinal, parse_cardinals,
    parse_utf8_list,
};
pub use geom::{Edge, Rect};
pub use hyprland::{
    MAX_JSON_BYTES, ParseError, WorkspaceInfo, mark_active, parse_active_window,
    parse_active_workspace, parse_workspaces,
};
pub use keymap::virtual_keymap;
pub use keys::{Stroke, stroke_char, stroke_named};
pub use session::{SessionKind, detect};
pub use strut::strut_partial;
pub use touchdev::{InputDevice, is_direct_touch, parse_input_devices, touchscreens};
