//! Shell iced application.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use iced::event::{self, Event};
use iced::keyboard::{self, Key as IcedKey};
use iced::mouse;
use iced::time;
use iced::widget::{Column, Row, button, column, container, row, scrollable, text, text_input};
use iced::{Alignment, Color, Element, Length, Size, Subscription, Task, Theme, window};
use icedcoffee_core::{
    AutoHide, BarModel, Config, DockItem, Gesture, Item, ItemKind, KeyEffect, KeyId, Keyboard,
    LauncherState, Notice, Phase, PointerKind, PowerAction, Readings, Sample, Theme as AppTheme,
    Tracker, bar_thickness, dismiss_direction, keyboard_visible, merge_dock, needs_confirm,
    place_bar, policy_from, render_bar, resolve_touch,
};
use icedcoffee_platform::{SessionKind, detect, stroke_char, stroke_named};

use crate::config_io::{load_config, load_theme};
use crate::dbus_notify::SharedInbox;
use crate::desktop;
use crate::ipc_server::IpcMailbox;
use crate::paths::application_dirs;
use crate::readings::{SensorState, local_offset_min};
use crate::spawn::{spawn_argv, validate_spawn_argv};
use crate::ui::{bar_button_for, item_height, item_label, panel_style, total_window_height};
use crate::workspace::{self, WmState, touch_device_present};

/// Field that receives keyboard input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FocusField {
    None,
    Launcher,
}

/// Shell UI state.
pub struct ShellState {
    config: Config,
    config_path: PathBuf,
    theme: AppTheme,
    mailbox: IpcMailbox,
    inbox: SharedInbox,
    sensors: SensorState,
    readings: Readings,
    bar: BarModel,
    wm: WmState,
    launcher: LauncherState,
    entries: Vec<icedcoffee_core::Entry>,
    launcher_open: bool,
    history_open: bool,
    power_open: bool,
    power_armed: Option<PowerAction>,
    keyboard: Keyboard,
    keyboard_toggle: bool,
    focus: FocusField,
    launcher_query: String,
    launcher_cursor: usize,
    dock_visible: bool,
    dock_items: Vec<DockItem>,
    tracker: Tracker,
    auto_hide: AutoHide,
    touch: bool,
    touch_seen: bool,
    output: icedcoffee_core::Output,
    pointer_inside: bool,
    cmd_outputs: BTreeMap<String, String>,
    cmd_last: BTreeMap<String, u64>,
    cmd_tx: std::sync::mpsc::Sender<(String, String)>,
    cmd_rx: std::sync::mpsc::Receiver<(String, String)>,
    cmd_running: bool,
    x11_strut_done: bool,
    session: SessionKind,
    now_tick: u64,
}

#[derive(Debug, Clone)]
pub enum ShellMessage {
    Tick(Instant),
    Iced(Event),
    BarItem(usize, bool),
    LauncherQuery(String),
    LauncherSelect(usize),
    CloseLauncher,
    ToggleLauncher,
    ToggleKeyboard,
    ToggleHistory,
    TogglePower,
    PowerPick(PowerAction),
    NoticeClose(u32),
    KeyPress(KeyId),
    DockPress(usize),
    Resize(Size),
}

impl ShellState {
    fn boot(
        config: Config,
        config_path: PathBuf,
        theme: AppTheme,
        mailbox: IpcMailbox,
        inbox: SharedInbox,
    ) -> Self {
        let cfg = config.clone();
        let entries = desktop::load_applications(&application_dirs());
        let touch_dev = touch_device_present();
        let touch = resolve_touch(cfg.input.touch, touch_dev, false);
        let dock_items = merge_dock(&pinned_entries(&cfg, &entries), &[]);
        let mut sensors = SensorState::new();
        let offset = local_offset_min();
        let mut readings = sensors.sample(offset);
        readings.notification_count = inbox
            .lock()
            .map(|g| g.visible(cfg.notifications.max_visible as usize).len() as u32)
            .unwrap_or(0);
        let bar = render_bar(&cfg, &readings).unwrap_or_else(|_| BarModel {
            left: Vec::new(),
            center: Vec::new(),
            right: Vec::new(),
        });
        let session = detect(
            std::env::var("WAYLAND_DISPLAY").ok().as_deref(),
            std::env::var("DISPLAY").ok().as_deref(),
        );
        let dock_enabled = cfg.dock.enabled;
        let (cmd_tx, cmd_rx) = std::sync::mpsc::channel();
        let mut state = Self {
            launcher: LauncherState::new(),
            auto_hide: AutoHide::new(cfg.bar.auto_hide, u64::from(cfg.bar.auto_hide_ms)),
            tracker: Tracker::new(policy_from(&cfg)),
            keyboard: Keyboard::new(cfg.keyboard.layout),
            config: cfg,
            config_path,
            theme,
            mailbox,
            inbox,
            sensors,
            readings,
            bar,
            wm: WmState::default(),
            entries,
            launcher_open: false,
            history_open: false,
            power_open: false,
            power_armed: None,
            keyboard_toggle: false,
            focus: FocusField::None,
            launcher_query: String::new(),
            launcher_cursor: 0,
            dock_visible: dock_enabled,
            dock_items,
            touch,
            touch_seen: false,
            output: icedcoffee_core::Output {
                width: 1920,
                height: 1080,
            },
            pointer_inside: false,
            cmd_outputs: BTreeMap::new(),
            cmd_last: BTreeMap::new(),
            cmd_tx,
            cmd_rx,
            cmd_running: false,
            x11_strut_done: false,
            session,
            now_tick: 0,
        };
        if let Some((w, h)) = workspace::screen_size() {
            state.output.width = w;
            state.output.height = h;
        }
        state
    }

    fn refresh_readings(&mut self) {
        let offset = local_offset_min();
        self.readings = self.sensors.sample(offset);
        self.wm = workspace::poll_wm_state();
        self.readings.title = self.wm.title.clone();
        self.readings.workspaces = self.wm.workspaces.clone();
        self.readings.commands = self.cmd_outputs.clone();
        let Ok(guard) = self.inbox.lock() else {
            return;
        };
        self.readings.notification_count = guard
            .visible(self.config.notifications.max_visible as usize)
            .len() as u32;
        if let Ok(model) = render_bar(&self.config, &self.readings) {
            self.bar = model;
        }
    }

    fn handle_ipc(&mut self) {
        let pending = self.mailbox.drain();
        if pending.reload {
            self.config = load_config(&self.config_path);
            self.theme = load_theme(&self.config);
            self.touch = resolve_touch(
                self.config.input.touch,
                touch_device_present(),
                self.touch_seen,
            );
        }
        if pending.quit {
            std::process::exit(0);
        }
        if pending.toggle_launcher {
            self.launcher_open = !self.launcher_open;
            self.focus = if self.launcher_open {
                FocusField::Launcher
            } else {
                FocusField::None
            };
        }
        if pending.toggle_keyboard {
            self.keyboard_toggle = !self.keyboard_toggle;
        }
        if pending.toggle_dock {
            self.dock_visible = !self.dock_visible;
        }
        for (app, summary, body) in pending.notify {
            let now_ms = self.now_tick;
            let notice = Notice {
                id: 0,
                app,
                summary,
                body,
                actions: Vec::new(),
                created_ms: now_ms,
                timeout_ms: u64::from(self.config.notifications.timeout_ms),
            };
            match self.inbox.lock() {
                Ok(mut g) => {
                    g.push(notice);
                }
                Err(e) => {
                    e.into_inner().push(notice);
                }
            }
        }
        if pending.show_editor {
            if let Ok(path) = std::env::current_exe() {
                let _ = std::process::Command::new(path).arg("editor").spawn();
            }
        }
    }

    fn update(&mut self, message: ShellMessage) -> Task<ShellMessage> {
        match message {
            ShellMessage::Tick(_now) => {
                let ms = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_millis() as u64)
                    .unwrap_or(0);
                self.now_tick = ms;
                self.handle_ipc();
                self.auto_hide.tick(ms);
                if ms % 1000 < 100 {
                    self.refresh_readings();
                    self.run_due_commands(ms);
                }
                match self.inbox.lock() {
                    Ok(mut guard) => guard.expire(ms),
                    Err(poison) => poison.into_inner().expire(ms),
                }
                for g in self.tracker.poll(ms) {
                    if let Gesture::Swipe {
                        direction, x, y, ..
                    } = g
                    {
                        if dismiss_direction(direction) {
                            if let Some(id) = self.notice_at(x, y) {
                                match self.inbox.lock() {
                                    Ok(mut inbox) => inbox.close(id),
                                    Err(e) => e.into_inner().close(id),
                                }
                            }
                        }
                    }
                }
                if !self.x11_strut_done {
                    self.try_x11_strut();
                }
                Task::none()
            }
            ShellMessage::Iced(ev) => {
                self.handle_event(ev);
                Task::none()
            }
            ShellMessage::Resize(_size) => Task::none(),
            ShellMessage::BarItem(idx, center) => self.on_bar_item(idx, center),
            ShellMessage::ToggleLauncher => {
                self.launcher_open = !self.launcher_open;
                self.focus = if self.launcher_open {
                    FocusField::Launcher
                } else {
                    FocusField::None
                };
                Task::none()
            }
            ShellMessage::CloseLauncher => {
                self.launcher_open = false;
                self.focus = FocusField::None;
                Task::none()
            }
            ShellMessage::ToggleKeyboard => {
                self.keyboard_toggle = !self.keyboard_toggle;
                Task::none()
            }
            ShellMessage::ToggleHistory => {
                self.history_open = !self.history_open;
                Task::none()
            }
            ShellMessage::TogglePower => {
                self.power_open = !self.power_open;
                self.power_armed = None;
                Task::none()
            }
            ShellMessage::PowerPick(action) => {
                if needs_confirm(action) {
                    if self.power_armed == Some(action) {
                        self.spawn_power(action);
                        self.power_armed = None;
                    } else {
                        self.power_armed = Some(action);
                    }
                } else {
                    self.spawn_power(action);
                }
                Task::none()
            }
            ShellMessage::NoticeClose(id) => {
                match self.inbox.lock() {
                    Ok(mut g) => g.close(id),
                    Err(e) => e.into_inner().close(id),
                }
                Task::none()
            }
            ShellMessage::LauncherQuery(q) => {
                self.launcher_query = q;
                self.launcher_cursor = self.launcher_query.len();
                self.launcher
                    .set_query(self.launcher_query.clone(), &self.entries);
                Task::none()
            }
            ShellMessage::LauncherSelect(row) => {
                let ranked = icedcoffee_core::rank(&self.launcher_query, &self.entries);
                if let Some(&ix) = ranked.get(row) {
                    self.launcher.selected = ranked.iter().position(|&v| v == ix).unwrap_or(0);
                    self.activate_launcher_selection();
                }
                Task::none()
            }
            ShellMessage::KeyPress(id) => {
                self.on_key(id);
                Task::none()
            }
            ShellMessage::DockPress(i) => {
                if let Some(item) = self.dock_items.get(i) {
                    if !item.argv.is_empty() && validate_spawn_argv(&item.argv).is_ok() {
                        let _ = spawn_argv(&item.argv);
                    }
                }
                Task::none()
            }
        }
    }

    fn on_bar_item(&mut self, idx: usize, center: bool) -> Task<ShellMessage> {
        let items = if center {
            &self.bar.center
        } else {
            let left_len = self.bar.left.len();
            if idx < left_len {
                &self.bar.left
            } else {
                &self.bar.right
            }
        };
        let item = if center {
            items.get(idx)
        } else if idx < self.bar.left.len() {
            self.bar.left.get(idx)
        } else {
            self.bar.right.get(idx - self.bar.left.len())
        };
        let Some(item) = item else {
            return Task::none();
        };
        match item.kind {
            ItemKind::Launcher => Task::done(ShellMessage::ToggleLauncher),
            ItemKind::Keyboard => Task::done(ShellMessage::ToggleKeyboard),
            ItemKind::Notifications => Task::done(ShellMessage::ToggleHistory),
            ItemKind::Power => Task::done(ShellMessage::TogglePower),
            ItemKind::Workspace { id } => {
                workspace::switch_workspace(id);
                Task::none()
            }
            _ => Task::none(),
        }
    }

    fn activate_launcher_selection(&mut self) {
        let Some(ix) = self.launcher.selected_entry() else {
            return;
        };
        let Some(entry) = self.entries.get(ix) else {
            return;
        };
        let mut argv = entry.exec.clone();
        if argv.is_empty() {
            return;
        }
        if validate_spawn_argv(&argv).is_err() {
            return;
        }
        if entry.terminal {
            if self.config.launcher.terminal.is_empty() {
                self.launcher_query = "no terminal configured".into();
                return;
            }
            let mut prefix = self.config.launcher.terminal.clone();
            prefix.extend(argv);
            argv = prefix;
        }
        if validate_spawn_argv(&argv).is_ok() {
            let _ = spawn_argv(&argv);
        }
        self.launcher_open = false;
        self.focus = FocusField::None;
    }

    fn spawn_power(&self, action: PowerAction) {
        let argv: Vec<String> = icedcoffee_core::power_argv(action)
            .iter()
            .map(|s| (*s).to_string())
            .collect();
        if validate_spawn_argv(&argv).is_ok() {
            let _ = spawn_argv(&argv);
        }
    }

    fn on_key(&mut self, id: KeyId) {
        if id == KeyId::Hide {
            self.keyboard_toggle = false;
            return;
        }
        if self.config.keyboard.system && self.session == SessionKind::X11 {
            inject_x11(id);
        }
        match self.focus {
            FocusField::Launcher => {
                let effect =
                    self.keyboard
                        .press(id, &mut self.launcher_query, &mut self.launcher_cursor);
                self.launcher.query.clone_from(&self.launcher_query);
                self.launcher.cursor = self.launcher_cursor;
                if let Some(eff) = self.launcher.apply_text_effect(effect, &self.entries) {
                    if eff == KeyEffect::Submit {
                        self.activate_launcher_selection();
                    }
                    if eff == KeyEffect::Hide {
                        self.keyboard_toggle = false;
                    }
                }
            }
            FocusField::None => {}
        }
    }

    #[allow(clippy::collapsible_match)]
    fn handle_event(&mut self, ev: Event) {
        match ev {
            Event::Mouse(mouse::Event::CursorMoved { position }) => {
                let thick = u32::from(bar_thickness(
                    self.config.bar.thickness,
                    self.touch,
                    self.config.input.min_target,
                ));
                let bar_rect = place_bar(
                    self.config.bar.edge,
                    self.output,
                    thick,
                    u32::from(self.config.bar.margin),
                    !self.auto_hide.shown(),
                    u32::from(self.config.bar.peek),
                );
                self.pointer_inside = position.x as i32 >= bar_rect.x
                    && position.y as i32 >= bar_rect.y
                    && position.x < (bar_rect.x + bar_rect.width as i32) as f32
                    && position.y < (bar_rect.y + bar_rect.height as i32) as f32;
                let ms = self.now_tick;
                self.auto_hide.pointer(self.pointer_inside, ms);
            }
            Event::Touch(iced::touch::Event::FingerPressed { id, position }) => {
                self.touch_seen = true;
                self.touch = resolve_touch(self.config.input.touch, true, true);
                self.push_sample(position.x, position.y, Phase::Down, id.0);
            }
            Event::Touch(iced::touch::Event::FingerMoved { id, position }) => {
                self.push_sample(position.x, position.y, Phase::Move, id.0);
            }
            Event::Touch(iced::touch::Event::FingerLifted { id, position }) => {
                self.push_sample(position.x, position.y, Phase::Up, id.0);
            }
            Event::Touch(iced::touch::Event::FingerLost { id, position }) => {
                self.push_sample(position.x, position.y, Phase::Cancel, id.0);
            }
            Event::Keyboard(keyboard::Event::KeyPressed { key, .. }) => {
                if self.launcher_open {
                    match key {
                        IcedKey::Named(keyboard::key::Named::ArrowUp) => {
                            self.launcher.move_selection(-1);
                        }
                        IcedKey::Named(keyboard::key::Named::ArrowDown) => {
                            self.launcher.move_selection(1);
                        }
                        IcedKey::Named(keyboard::key::Named::Enter) => {
                            self.activate_launcher_selection();
                        }
                        IcedKey::Named(keyboard::key::Named::Escape) => {
                            self.launcher_open = false;
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    fn push_sample(&mut self, x: f32, y: f32, phase: Phase, id: u64) {
        let s = Sample {
            kind: PointerKind::Touch,
            phase,
            id,
            x: x as i32,
            y: y as i32,
            time_ms: self.now_tick,
        };
        let gestures = self.tracker.push(s);
        self.apply_gestures(gestures);
    }

    fn apply_gestures(&mut self, gestures: Vec<Gesture>) {
        for g in gestures {
            if let Gesture::Swipe {
                direction, x, y, ..
            } = g
            {
                if dismiss_direction(direction) {
                    if let Some(id) = self.notice_at(x, y) {
                        match self.inbox.lock() {
                            Ok(mut inbox) => inbox.close(id),
                            Err(e) => e.into_inner().close(id),
                        }
                    }
                }
            }
        }
    }

    fn notice_at(&self, _x: i32, y: i32) -> Option<u32> {
        if !self.history_open {
            return None;
        }
        let bar_h = i32::from(bar_thickness(
            self.config.bar.thickness,
            self.touch,
            self.config.input.min_target,
        ));
        let Ok(guard) = self.inbox.lock() else {
            return None;
        };
        let visible = guard.visible(self.config.notifications.max_visible as usize);
        let idx = crate::ui::notice_row(y, bar_h, 72, visible.len())?;
        visible.get(idx).map(|n| n.id)
    }

    fn run_due_commands(&mut self, now: u64) {
        while let Ok((name, line)) = self.cmd_rx.try_recv() {
            self.cmd_outputs.insert(name, line);
            self.cmd_running = false;
        }
        if self.cmd_running {
            return;
        }
        for spec in &self.config.command {
            let last = self.cmd_last.get(&spec.name).copied().unwrap_or(0);
            if last != 0 && now.saturating_sub(last) < spec.interval_ms {
                continue;
            }
            if validate_spawn_argv(&spec.argv).is_err() {
                continue;
            }
            self.cmd_running = true;
            self.cmd_last.insert(spec.name.clone(), now);
            let argv = spec.argv.clone();
            let name = spec.name.clone();
            let timeout = spec.timeout_ms;
            let tx = self.cmd_tx.clone();
            std::thread::spawn(move || {
                let text = crate::spawn::capture_argv(&argv, timeout).unwrap_or_default();
                let line = icedcoffee_core::sanitize_output(&text);
                let _ = tx.send((name, line));
            });
            break;
        }
    }

    fn try_x11_strut(&mut self) {
        if self.session != SessionKind::X11 {
            self.x11_strut_done = true;
            return;
        }
        let applied = workspace::x11_wm::with_x11(|conn| {
            let thick = u32::from(bar_thickness(
                self.config.bar.thickness,
                self.touch,
                self.config.input.min_target,
            ));
            let rect = place_bar(
                self.config.bar.edge,
                self.output,
                thick,
                u32::from(self.config.bar.margin),
                false,
                u32::from(self.config.bar.peek),
            );
            let edge = match self.config.bar.edge {
                icedcoffee_core::Edge::Top => icedcoffee_platform::Edge::Top,
                icedcoffee_core::Edge::Bottom => icedcoffee_platform::Edge::Bottom,
                icedcoffee_core::Edge::Left => icedcoffee_platform::Edge::Left,
                icedcoffee_core::Edge::Right => icedcoffee_platform::Edge::Right,
            };
            let bar = icedcoffee_platform::Rect {
                x: rect.x,
                y: rect.y,
                width: rect.width,
                height: rect.height,
            };
            conn.apply_bar_strut(edge, bar, self.output.width, self.output.height)
                .is_ok()
        });
        if applied == Some(true) {
            self.x11_strut_done = true;
        }
    }
}

fn pinned_entries(cfg: &Config, all: &[icedcoffee_core::Entry]) -> Vec<icedcoffee_core::Entry> {
    let mut out = Vec::new();
    for pin in &cfg.dock.pinned {
        for e in all {
            if e.desktop_id == *pin || e.name == *pin {
                out.push(e.clone());
                break;
            }
        }
    }
    out
}

fn inject_x11(id: KeyId) {
    let stroke = match id {
        KeyId::Char(c) => stroke_char(c),
        KeyId::Space => stroke_char(' '),
        KeyId::Backspace => stroke_named("backspace"),
        KeyId::Enter => stroke_named("enter"),
        KeyId::Left => stroke_named("left"),
        KeyId::Right => stroke_named("right"),
        _ => None,
    };
    if let Some(stroke) = stroke {
        let _ = workspace::inject_key(stroke.keycode, stroke.shift);
    }
}

fn subscription(_state: &ShellState) -> Subscription<ShellMessage> {
    Subscription::batch([
        time::every(Duration::from_millis(100)).map(ShellMessage::Tick),
        event::listen_with(|ev, _status, _id| Some(ShellMessage::Iced(ev))),
        window::resize_events().map(|(_id, size)| ShellMessage::Resize(size)),
    ])
}

fn view(state: &ShellState) -> Element<'_, ShellMessage> {
    let kb_shown = keyboard_visible(
        state.config.keyboard.mode,
        state.touch,
        state.focus != FocusField::None,
        state.keyboard_toggle,
    );
    let thick = total_window_height(&state.config, state.touch, kb_shown);
    let mut root = Column::new().spacing(4);
    if state.auto_hide.shown() || !state.config.bar.auto_hide {
        root = root.push(bar_view(state));
    }
    if state.launcher_open && state.config.launcher.enabled {
        root = root.push(launcher_view(state));
    }
    if state.history_open {
        root = root.push(history_view(state));
    }
    if state.power_open {
        root = root.push(power_view(state));
    }
    if state.dock_visible && state.config.dock.enabled {
        root = root.push(dock_view(state));
    }
    if kb_shown {
        root = root.push(keyboard_view(state));
    }
    let _ = thick;
    container(root)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(panel_style(&state.theme))
        .into()
}

fn bar_view(state: &ShellState) -> Element<'_, ShellMessage> {
    let h = item_height(&state.theme, state.touch, state.config.input.min_target);
    let left = row_items(&state.bar.left, state, false, 0, h);
    let center = row_items(&state.bar.center, state, true, 0, h);
    let right = row_items(&state.bar.right, state, false, state.bar.left.len(), h);
    let bar_row = row![left, center, right]
        .spacing(4)
        .align_y(Alignment::Center)
        .height(Length::Shrink);
    container(bar_row)
        .width(Length::Fill)
        .style(panel_style(&state.theme))
        .into()
}

fn row_items<'a>(
    items: &'a [Item],
    state: &'a ShellState,
    center: bool,
    offset: usize,
    height: f32,
) -> Element<'a, ShellMessage> {
    let mut r = Row::new().spacing(4);
    if center {
        r = r.width(Length::Fill).align_y(Alignment::Center);
    }
    for (i, item) in items.iter().enumerate() {
        let idx = offset + i;
        let item = item.clone();
        let kind = item.kind.clone();
        let lbl = item_label(&item, &state.theme);
        let theme = state.theme.clone();
        let style_item = item.clone();
        let mut b = button(lbl)
            .padding(4)
            .height(height)
            .style(move |_: &Theme, status| bar_button_for(&theme, &style_item, status));
        if matches!(
            kind,
            ItemKind::Launcher
                | ItemKind::Keyboard
                | ItemKind::Notifications
                | ItemKind::Power
                | ItemKind::Workspace { .. }
        ) {
            b = b.on_press(ShellMessage::BarItem(idx, center));
        }
        r = r.push(b);
    }
    r.into()
}

fn launcher_view(state: &ShellState) -> Element<'_, ShellMessage> {
    let input = text_input(&state.config.launcher.prompt, &state.launcher_query)
        .on_input(ShellMessage::LauncherQuery)
        .padding(8);
    let mut list = Column::new().spacing(2);
    let ranked = icedcoffee_core::rank(&state.launcher_query, &state.entries);
    for (row, &ix) in ranked
        .iter()
        .take(state.config.launcher.max_results as usize)
        .enumerate()
    {
        let Some(entry) = state.entries.get(ix) else {
            continue;
        };
        let selected = state.launcher.selected_entry() == Some(ix);
        let label = text(entry.name.clone()).size(f32::from(state.theme.font_size));
        let model = Item {
            kind: ItemKind::Text,
            label: entry.name.clone(),
            active: selected,
            urgent: false,
        };
        let theme = state.theme.clone();
        let model = model.clone();
        list = list.push(
            button(label)
                .width(Length::Fill)
                .on_press(ShellMessage::LauncherSelect(row))
                .style(move |_: &Theme, status| bar_button_for(&theme, &model, status)),
        );
    }
    container(
        column![
            input,
            scrollable(list).height(Length::Fixed(240.0)),
            button(text("Close")).on_press(ShellMessage::CloseLauncher),
        ]
        .spacing(6)
        .padding(8),
    )
    .style(panel_style(&state.theme))
    .into()
}

fn history_view(state: &ShellState) -> Element<'_, ShellMessage> {
    let mut col = Column::new().spacing(4);
    let notes = match state.inbox.lock() {
        Ok(g) => g
            .visible(state.config.notifications.max_visible as usize)
            .to_vec(),
        Err(e) => e
            .into_inner()
            .visible(state.config.notifications.max_visible as usize)
            .to_vec(),
    };
    for n in notes {
        col = col.push(
            row![
                text(format!("{}: {}", n.app, n.summary)).width(Length::Fill),
                button(text("x")).on_press(ShellMessage::NoticeClose(n.id)),
            ]
            .spacing(8),
        );
    }
    container(col.padding(8))
        .width(Length::Fixed(state.config.notifications.width as f32))
        .style(panel_style(&state.theme))
        .into()
}

fn power_view(state: &ShellState) -> Element<'_, ShellMessage> {
    let actions = [
        PowerAction::Lock,
        PowerAction::Suspend,
        PowerAction::Reboot,
        PowerAction::Poweroff,
    ];
    let mut col = Column::new().spacing(4);
    for a in actions {
        let armed = state.power_armed == Some(a);
        let label = if armed {
            format!("{a:?} again")
        } else {
            format!("{a:?}")
        };
        col = col.push(
            button(text(label))
                .width(Length::Fill)
                .on_press(ShellMessage::PowerPick(a)),
        );
    }
    container(col.padding(8))
        .style(panel_style(&state.theme))
        .into()
}

fn dock_view(state: &ShellState) -> Element<'_, ShellMessage> {
    let size = state.config.dock.icon.max(state.config.input.min_target) as f32;
    let mut r = Row::new().spacing(4);
    for (i, item) in state.dock_items.iter().enumerate() {
        let ch = item.name.chars().next().unwrap_or('?');
        r = r.push(
            button(text(ch.to_string()))
                .width(size)
                .height(size)
                .on_press(ShellMessage::DockPress(i)),
        );
    }
    container(r.padding(4))
        .style(panel_style(&state.theme))
        .into()
}

fn keyboard_view(state: &ShellState) -> Element<'_, ShellMessage> {
    let key_min = if state.touch { 44.0 } else { 36.0 };
    let mut col = Column::new().spacing(4);
    for row in state.keyboard.rows() {
        let mut r = Row::new().spacing(4);
        for key in row {
            let flex = key.flex.max(1);
            let w = if matches!(key.id, KeyId::Space) {
                Length::FillPortion(flex)
            } else {
                Length::Fixed(key_min * flex as f32)
            };
            r = r.push(
                button(text(key.label.clone()))
                    .width(w)
                    .height(key_min)
                    .on_press(ShellMessage::KeyPress(key.id)),
            );
        }
        col = col.push(r);
    }
    container(col.padding(6))
        .height(Length::Fixed(state.config.keyboard.height as f32))
        .style(panel_style(&state.theme))
        .into()
}

fn window_settings(state: &ShellState, kb: bool) -> window::Settings {
    let thick = total_window_height(&state.config, state.touch, kb);
    let (w, h) = match state.config.bar.edge {
        icedcoffee_core::Edge::Top | icedcoffee_core::Edge::Bottom => (state.output.width, thick),
        icedcoffee_core::Edge::Left | icedcoffee_core::Edge::Right => (thick, state.output.height),
    };
    let rect = place_bar(
        state.config.bar.edge,
        state.output,
        thick,
        u32::from(state.config.bar.margin),
        false,
        u32::from(state.config.bar.peek),
    );
    window::Settings {
        size: Size::new(w as f32, h as f32),
        position: window::Position::Specific(iced::Point::new(rect.x as f32, rect.y as f32)),
        decorations: false,
        transparent: true,
        resizable: false,
        level: window::Level::AlwaysOnTop,
        platform_specific: window::settings::PlatformSpecific {
            application_id: icedcoffee_platform::WINDOW_CLASS.to_string(),
            ..window::settings::PlatformSpecific::default()
        },
        ..window::Settings::default()
    }
}

fn app_style(_state: &ShellState, _theme: &Theme) -> iced::theme::Style {
    iced::theme::Style {
        background_color: Color::TRANSPARENT,
        text_color: Color::WHITE,
    }
}

pub fn run_x11(
    config: Config,
    config_path: PathBuf,
    theme: AppTheme,
    mailbox: IpcMailbox,
    inbox: SharedInbox,
) -> iced::Result {
    let boot_cfg = config.clone();
    let boot_path = config_path.clone();
    let boot_theme = theme.clone();
    let boot_mail = mailbox.clone();
    let boot_inbox = inbox.clone();
    let probe = ShellState::boot(config, config_path, theme, mailbox, inbox);
    let win = window_settings(&probe, false);
    iced::application(
        move || {
            (
                ShellState::boot(
                    boot_cfg.clone(),
                    boot_path.clone(),
                    boot_theme.clone(),
                    boot_mail.clone(),
                    boot_inbox.clone(),
                ),
                Task::none(),
            )
        },
        |state: &mut ShellState, msg: ShellMessage| state.update(msg),
        view,
    )
    .settings(iced::Settings {
        id: Some("icedcoffee".into()),
        antialiasing: false,
        ..iced::Settings::default()
    })
    .subscription(subscription)
    .window(win)
    .title(|_: &ShellState| String::from("icedcoffee"))
    .decorations(false)
    .transparent(true)
    .antialiasing(false)
    .style(app_style)
    .theme(Theme::Dark)
    .run()
}
