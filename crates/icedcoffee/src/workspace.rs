//! Window title and workspace polling.

use std::fs;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;

use icedcoffee_core::Workspace;
use icedcoffee_platform::{
    MAX_JSON_BYTES, WorkspaceInfo, mark_active, parse_active_window, parse_active_workspace,
    parse_workspaces,
};

/// Live title and workspace list.
#[derive(Debug, Clone, Default)]
pub struct WmState {
    pub title: String,
    pub workspaces: Vec<Workspace>,
}

/// Refreshes WM state from Hyprland or X11 when possible.
pub fn poll_wm_state() -> WmState {
    if let Some(json) = hyprland_query(b"j/activewindow") {
        if let Ok(title) = parse_active_window(&json) {
            let mut ws = WmState {
                title,
                workspaces: Vec::new(),
            };
            if let Some(wjson) = hyprland_query(b"j/workspaces") {
                if let Ok(mut list) = parse_workspaces(&wjson) {
                    if let Some(ajson) = hyprland_query(b"j/activeworkspace") {
                        if let Ok(id) = parse_active_workspace(&ajson) {
                            mark_active(&mut list, id);
                        }
                    }
                    ws.workspaces = map_workspaces(&list);
                }
            }
            if ws.workspaces.is_empty() {
                if let Some(ajson) = hyprland_query(b"j/activeworkspace") {
                    if let Ok(id) = parse_active_workspace(&ajson) {
                        let uid = u32::try_from(id.max(0)).unwrap_or(0);
                        ws.workspaces.push(Workspace {
                            id: uid,
                            name: format!("{uid}"),
                            active: true,
                            occupied: true,
                        });
                    }
                }
            }
            return ws;
        }
    }
    if let Some(state) = x11_wm::with_x11(|root| root.read_state()) {
        return state;
    }
    WmState::default()
}

fn map_workspaces(list: &[WorkspaceInfo]) -> Vec<Workspace> {
    list.iter()
        .map(|w| Workspace {
            id: u32::try_from(w.id.max(0)).unwrap_or(0),
            name: w.name.clone(),
            active: w.active,
            occupied: w.windows > 0,
        })
        .collect()
}

fn hypr_socket_path() -> Option<PathBuf> {
    let sig = std::env::var("HYPRLAND_INSTANCE_SIGNATURE").ok()?;
    let runtime = std::env::var_os("XDG_RUNTIME_DIR")?;
    Some(
        PathBuf::from(runtime)
            .join("hypr")
            .join(sig)
            .join(".socket.sock"),
    )
}

fn hyprland_query(cmd: &[u8]) -> Option<String> {
    let path = hypr_socket_path()?;
    let mut stream = UnixStream::connect(path).ok()?;
    stream.write_all(cmd).ok()?;
    let mut buf = Vec::new();
    let mut chunk = [0u8; 4096];
    loop {
        let n = stream.read(&mut chunk).ok()?;
        if n == 0 {
            break;
        }
        if buf.len() + n > MAX_JSON_BYTES {
            return None;
        }
        buf.extend_from_slice(&chunk[..n]);
    }
    String::from_utf8(buf).ok()
}

/// Switches workspace on Hyprland or X11.
pub fn switch_workspace(id: u32) {
    if hypr_socket_path().is_some() {
        let cmd = format!("dispatch workspace {id}");
        if let Some(path) = hypr_socket_path() {
            if let Ok(mut s) = UnixStream::connect(path) {
                let _ = s.write_all(cmd.as_bytes());
            }
        }
        return;
    }
    let _ = x11_wm::with_x11(|root| root.set_current_desktop(id));
}

/// Reads the X11 screen size when `DISPLAY` is available.
pub fn screen_size() -> Option<(u32, u32)> {
    x11_wm::with_x11(|root| (root.width, root.height))
}

/// Sends one XTest key stroke. Shift is pressed around the key when requested.
pub fn inject_key(keycode: u8, shift: bool) -> bool {
    x11_wm::with_x11(|root| root.inject_key(keycode, shift).is_ok()).unwrap_or(false)
}

/// X11 EWMH hooks for the bar process.
pub mod x11_wm {
    use super::WmState;
    use icedcoffee_platform::{
        ATOM_ACTIVE, ATOM_NAME, ATOM_STATE, ATOM_STATE_ABOVE, ATOM_STRUT, ATOM_STRUT_PARTIAL,
        ATOM_WINDOW_TYPE, ATOM_WINDOW_TYPE_DOCK, parse_cardinal, parse_cardinals, parse_utf8_list,
        strut_partial,
    };
    use x11rb::connection::Connection;
    use x11rb::protocol::xproto::{
        AtomEnum, CLIENT_MESSAGE_EVENT, ClientMessageData, ClientMessageEvent, ConnectionExt as _,
        EventMask, PropMode,
    };
    use x11rb::protocol::xtest::ConnectionExt as _;
    use x11rb::rust_connection::RustConnection;
    use x11rb::wrapper::ConnectionExt as _;

    fn local_host() -> Vec<u8> {
        std::fs::read("/proc/sys/kernel/hostname")
            .unwrap_or_default()
            .into_iter()
            .take_while(|byte| *byte != b'\n' && *byte != 0)
            .collect()
    }

    /// Open X11 connection rooted at the default screen.
    pub struct X11Root {
        conn: RustConnection,
        root: u32,
        /// Screen width in pixels.
        pub width: u32,
        /// Screen height in pixels.
        pub height: u32,
    }

    impl X11Root {
        fn open() -> Option<Self> {
            if let Ok((conn, screen_num)) = RustConnection::connect(None) {
                return Self::from_setup(conn, screen_num);
            }
            Self::open_abstract()
        }

        fn open_abstract() -> Option<Self> {
            use std::os::linux::net::SocketAddrExt;
            use x11rb::reexports::x11rb_protocol::parse_display::parse_display;
            use x11rb::reexports::x11rb_protocol::xauth::{Family, get_auth};
            let name = std::env::var("DISPLAY").ok()?;
            let parsed = parse_display(Some(&name)).ok()?;
            let socket_name = format!("/tmp/.X11-unix/X{}", parsed.display);
            let addr =
                std::os::unix::net::SocketAddr::from_abstract_name(socket_name.as_bytes()).ok()?;
            let unix = std::os::unix::net::UnixStream::connect_addr(&addr).ok()?;
            let (stream, _) = x11rb::rust_connection::DefaultStream::from_unix_stream(unix).ok()?;
            let host = local_host();
            let (auth_name, auth_data) = get_auth(Family::LOCAL, &host, parsed.display)
                .ok()
                .flatten()
                .unwrap_or_else(|| (Vec::new(), Vec::new()));
            let screen = usize::from(parsed.screen);
            let conn = RustConnection::connect_to_stream_with_auth_info(
                stream, screen, auth_name, auth_data,
            )
            .ok()?;
            Self::from_setup(conn, screen)
        }

        fn from_setup(conn: RustConnection, screen_num: usize) -> Option<Self> {
            let screen = conn.setup().roots.get(screen_num)?;
            Some(Self {
                root: screen.root,
                width: u32::from(screen.width_in_pixels),
                height: u32::from(screen.height_in_pixels),
                conn,
            })
        }

        fn atom(&self, name: &[u8]) -> Option<u32> {
            self.conn
                .intern_atom(false, name)
                .ok()?
                .reply()
                .ok()
                .map(|r| r.atom)
        }

        fn prop_bytes(&self, window: u32, atom: u32) -> Option<Vec<u8>> {
            let reply = self
                .conn
                .get_property(false, window, atom, AtomEnum::ANY, 0, 2048)
                .ok()?
                .reply()
                .ok()?;
            Some(reply.value)
        }

        /// Reads workspace names and the active window title.
        pub fn read_state(&self) -> WmState {
            let Some(current_atom) = self.atom(b"_NET_CURRENT_DESKTOP") else {
                return WmState::default();
            };
            let Some(count_atom) = self.atom(b"_NET_NUMBER_OF_DESKTOPS") else {
                return WmState::default();
            };
            let names_atom = self.atom(b"_NET_DESKTOP_NAMES");
            let active_atom = self.atom(ATOM_ACTIVE.as_bytes());
            let name_atom = self.atom(ATOM_NAME.as_bytes());
            let wm_name = self.atom(b"WM_NAME");
            let current = self
                .prop_bytes(self.root, current_atom)
                .as_deref()
                .and_then(parse_cardinal)
                .unwrap_or(0);
            let count = self
                .prop_bytes(self.root, count_atom)
                .as_deref()
                .and_then(parse_cardinal)
                .unwrap_or(1)
                .clamp(1, 64);
            let names = names_atom
                .and_then(|atom| self.prop_bytes(self.root, atom))
                .map(|bytes| parse_utf8_list(&bytes))
                .unwrap_or_default();
            let mut workspaces = Vec::new();
            for i in 0..count {
                let name = names
                    .get(i as usize)
                    .cloned()
                    .filter(|n| !n.is_empty())
                    .unwrap_or_else(|| format!("{i}"));
                workspaces.push(icedcoffee_core::Workspace {
                    id: i,
                    name,
                    active: i == current,
                    occupied: i == current,
                });
            }
            let mut title = String::new();
            if let Some(atom) = active_atom {
                if let Some(bytes) = self.prop_bytes(self.root, atom) {
                    if let Some(win) = parse_cardinal(&bytes) {
                        if let Some(natom) = name_atom {
                            if let Some(raw) = self.prop_bytes(win, natom) {
                                title = String::from_utf8_lossy(&raw)
                                    .trim_end_matches('\u{0}')
                                    .trim()
                                    .to_string();
                            }
                        }
                        if title.is_empty() {
                            if let Some(natom) = wm_name {
                                if let Some(raw) = self.prop_bytes(win, natom) {
                                    title = String::from_utf8_lossy(&raw)
                                        .trim_end_matches('\u{0}')
                                        .trim()
                                        .to_string();
                                }
                            }
                        }
                    }
                }
            }
            WmState { title, workspaces }
        }

        /// Sets the active workspace desktop index.
        pub fn set_current_desktop(&self, id: u32) -> Result<(), ()> {
            let atom = self.atom(b"_NET_CURRENT_DESKTOP").ok_or(())?;
            let event = ClientMessageEvent {
                response_type: CLIENT_MESSAGE_EVENT,
                format: 32,
                sequence: 0,
                window: self.root,
                type_: atom,
                data: ClientMessageData::from([id, 0, 0, 0, 0]),
            };
            self.conn
                .send_event(
                    false,
                    self.root,
                    EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY,
                    event,
                )
                .map_err(|_| ())?;
            self.conn.flush().map_err(|_| ())?;
            Ok(())
        }

        /// Applies dock strut after the window is mapped.
        pub fn apply_bar_strut(
            &self,
            edge: icedcoffee_platform::Edge,
            bar: icedcoffee_platform::Rect,
            screen_w: u32,
            screen_h: u32,
        ) -> Result<(), ()> {
            let win = self.find_bar_window().ok_or(())?;
            let values = strut_partial(edge, bar, screen_w, screen_h);
            let strut = self.atom(ATOM_STRUT_PARTIAL.as_bytes()).ok_or(())?;
            let strut4 = self.atom(ATOM_STRUT.as_bytes()).ok_or(())?;
            let win_type = self.atom(ATOM_WINDOW_TYPE.as_bytes()).ok_or(())?;
            let dock = self.atom(ATOM_WINDOW_TYPE_DOCK.as_bytes()).ok_or(())?;
            let state = self.atom(ATOM_STATE.as_bytes()).ok_or(())?;
            let above = self.atom(ATOM_STATE_ABOVE.as_bytes()).ok_or(())?;
            self.conn
                .change_property32(PropMode::REPLACE, win, strut, AtomEnum::CARDINAL, &values)
                .map_err(|_| ())?;
            self.conn
                .change_property32(
                    PropMode::REPLACE,
                    win,
                    strut4,
                    AtomEnum::CARDINAL,
                    &values[..4],
                )
                .map_err(|_| ())?;
            self.conn
                .change_property32(PropMode::REPLACE, win, win_type, AtomEnum::ATOM, &[dock])
                .map_err(|_| ())?;
            self.conn
                .change_property32(PropMode::REPLACE, win, state, AtomEnum::ATOM, &[above])
                .map_err(|_| ())?;
            let class = self.atom(b"WM_CLASS").ok_or(())?;
            let mut class_bytes =
                Vec::with_capacity(icedcoffee_platform::WINDOW_CLASS.len() * 2 + 2);
            class_bytes.extend_from_slice(icedcoffee_platform::WINDOW_CLASS.as_bytes());
            class_bytes.push(0);
            class_bytes.extend_from_slice(icedcoffee_platform::WINDOW_CLASS.as_bytes());
            class_bytes.push(0);
            self.conn
                .change_property8(
                    PropMode::REPLACE,
                    win,
                    class,
                    AtomEnum::STRING,
                    &class_bytes,
                )
                .map_err(|_| ())?;
            self.conn.flush().map_err(|_| ())?;
            Ok(())
        }

        /// Injects a key through the XTest extension.
        pub fn inject_key(&self, keycode: u8, shift: bool) -> Result<(), ()> {
            let shift_code = 50u8;
            if shift {
                self.fake(2, shift_code)?;
            }
            self.fake(2, keycode)?;
            self.fake(3, keycode)?;
            if shift {
                self.fake(3, shift_code)?;
            }
            self.conn.flush().map_err(|_| ())?;
            Ok(())
        }

        fn fake(&self, kind: u8, keycode: u8) -> Result<(), ()> {
            self.conn
                .xtest_fake_input(kind, keycode, 0, self.root, 0, 0, 0)
                .map_err(|_| ())?
                .check()
                .map_err(|_| ())
        }

        fn find_bar_window(&self) -> Option<u32> {
            let class_atom = self.atom(b"WM_CLASS")?;
            let name_atom = self.atom(b"_NET_WM_NAME")?;
            if let Some(list_atom) = self.atom(b"_NET_CLIENT_LIST") {
                if let Some(bytes) = self.prop_bytes(self.root, list_atom) {
                    if let Some(ids) = parse_cardinals(&bytes) {
                        for win in ids {
                            if self.names_bar(win, class_atom, name_atom) {
                                return Some(win);
                            }
                        }
                    }
                }
            }
            let mut queue = vec![self.root];
            let mut seen = 0u32;
            while let Some(win) = queue.pop() {
                seen += 1;
                if seen > 2000 {
                    break;
                }
                if win != self.root && self.names_bar(win, class_atom, name_atom) {
                    return Some(win);
                }
                if let Ok(cookie) = self.conn.query_tree(win) {
                    if let Ok(tree) = cookie.reply() {
                        queue.extend(tree.children);
                    }
                }
            }
            None
        }

        fn names_bar(&self, win: u32, class_atom: u32, name_atom: u32) -> bool {
            if let Some(raw) = self.prop_bytes(win, class_atom) {
                if bytes_has_name(&raw) {
                    return true;
                }
            }
            if let Some(raw) = self.prop_bytes(win, name_atom) {
                if bytes_has_name(&raw) {
                    return true;
                }
            }
            false
        }
    }

    fn bytes_has_name(raw: &[u8]) -> bool {
        String::from_utf8_lossy(raw)
            .to_ascii_lowercase()
            .contains("icedcoffee")
    }

    /// Calls `f` with the X11 root connection when connected.
    pub fn with_x11<F, R>(f: F) -> Option<R>
    where
        F: FnOnce(&X11Root) -> R,
    {
        let root = X11Root::open()?;
        Some(f(&root))
    }
}

pub fn touch_device_present() -> bool {
    let Ok(text) = fs::read_to_string("/proc/bus/input/devices") else {
        return false;
    };
    let devices = icedcoffee_platform::parse_input_devices(&text);
    !icedcoffee_platform::touchscreens(&devices).is_empty()
}
