//! Models for the icedcoffee bar, launcher, notifications, and touch keyboard.
//!
//! This crate does not open a display or a socket. The shell crate renders it.

mod bar;
mod clock;
mod command;
mod config;
mod dock;
mod editor;
mod ipc;
mod keyboard;
mod launcher;
mod layout;
mod notify;
mod power;
mod sample;
mod security;
mod theme;
mod touch;

pub use bar::{BarModel, Item, ItemKind, Readings, Workspace, render_bar};
pub use clock::{ClockError, format_clock};
pub use command::{CommandError, CommandSpec, sanitize_output, validate_command};
pub use config::{
    BarSection, ClockSection, CommandEntry, Config, ConfigError, DEFAULT_TOML, DockSection, Edge,
    InputSection, KeyboardLayout, KeyboardMode, KeyboardSection, LauncherSection, ModulesSection,
    NotificationsSection, ThemeSection, TouchMode, config_path, theme_for,
};
pub use dock::{DockItem, merge_dock};
pub use editor::{ColorSlot, EditorError, ThemeDraft};
pub use ipc::{IpcCommand, IpcError, parse_ipc};
pub use keyboard::{Key, KeyEffect, KeyId, Keyboard, Layer};
pub use launcher::{Entry, ExecError, LauncherState, parse_desktop, parse_exec, rank};
pub use layout::{
    AutoHide, Output, Rect, bar_thickness, pad, place_bar, place_center, place_dock, stack_notes,
};
pub use notify::{Inbox, Notice, dismiss_direction};
pub use power::{PowerAction, needs_confirm, power_argv};
pub use sample::{
    Battery, CpuTimes, Memory, NetDev, NetRate, bat_label, cpu_label, cpu_percent, mem_label,
    mem_percent, net_label, net_rate, parse_battery, parse_cpu, parse_meminfo, parse_netdev,
};
pub use security::{PathError, confined_join, runtime_socket};
pub use theme::{Rgba, Theme, builtin, builtin_names};
pub use touch::{
    Direction, Gesture, Phase, PointerKind, Sample, TouchPolicy, Tracker, contains,
    expand_to_target, keyboard_visible, policy_from, resolve_touch,
};
