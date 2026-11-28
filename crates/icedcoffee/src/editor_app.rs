//! Theme editor window.

use std::path::PathBuf;

use iced::widget::{
    Column, Row, button, column, container, pick_list, row, scrollable, text, text_input,
};
use iced::{Element, Length, Task, Theme};
use icedcoffee_core::{
    ColorSlot, Config, Readings, Theme as AppTheme, ThemeDraft, builtin_names, render_bar,
};

use crate::config_io::{load_config, resolve_config_path, save_theme, write_config};

/// Editor application state.
pub struct EditorState {
    draft: ThemeDraft,
    config: Config,
    config_path: PathBuf,
    focus_slot: Option<ColorSlot>,
    hex: String,
    hex_cursor: usize,
    keyboard: icedcoffee_core::Keyboard,
    keyboard_toggle: bool,
    touch_ui: bool,
}

#[derive(Debug, Clone)]
pub enum EditorMessage {
    PickBuiltin(String),
    HexInput(String),
    PickSlot(ColorSlot),
    Square,
    Rounded,
    Save,
    Key(icedcoffee_core::KeyId),
    ToggleKeyboard,
}

const SLOTS: &[ColorSlot] = &[
    ColorSlot::Bar,
    ColorSlot::Text,
    ColorSlot::Muted,
    ColorSlot::Accent,
    ColorSlot::Urgent,
    ColorSlot::Border,
    ColorSlot::Hover,
    ColorSlot::Input,
    ColorSlot::Keyboard,
    ColorSlot::Key,
];

/// Runs the theme editor subcommand.
pub fn run(config_arg: Option<&std::path::Path>) -> iced::Result {
    let config_path = resolve_config_path(config_arg);
    let config = load_config(&config_path);
    let theme = crate::config_io::load_theme(&config);
    let draft = ThemeDraft::from_theme(&theme);
    let touch_ui = icedcoffee_core::resolve_touch(
        config.input.touch,
        crate::workspace::touch_device_present(),
        false,
    );
    let boot_cfg = config.clone();
    let boot_path = config_path.clone();
    iced::application(
        move || {
            (
                EditorState {
                    draft: draft.clone(),
                    config: boot_cfg.clone(),
                    config_path: boot_path.clone(),
                    focus_slot: None,
                    hex: String::new(),
                    hex_cursor: 0,
                    keyboard: icedcoffee_core::Keyboard::new(boot_cfg.keyboard.layout),
                    keyboard_toggle: false,
                    touch_ui,
                },
                Task::none(),
            )
        },
        EditorState::update,
        EditorState::view,
    )
    .theme(Theme::Dark)
    .run()
}

impl EditorState {
    fn update(&mut self, msg: EditorMessage) -> Task<EditorMessage> {
        match msg {
            EditorMessage::PickBuiltin(name) => {
                if let Some(t) = icedcoffee_core::builtin(&name) {
                    self.draft = ThemeDraft::from_theme(&t);
                }
            }
            EditorMessage::PickSlot(slot) => {
                self.focus_slot = Some(slot);
                self.hex = slot_hex(self.draft.theme(), slot);
                self.hex_cursor = self.hex.len();
            }
            EditorMessage::HexInput(h) => {
                self.hex = h;
                self.hex_cursor = self.hex.len();
                if let Some(slot) = self.focus_slot {
                    let _ = self.draft.set_hex(slot, &self.hex);
                }
            }
            EditorMessage::Square => {
                let _ = self.draft.set_radius(0);
            }
            EditorMessage::Rounded => {
                let _ = self.draft.set_radius(12);
            }
            EditorMessage::Save => {
                if save_theme(&self.draft, &self.config_path).is_ok() {
                    self.config.theme.name = self.draft.theme().name.clone();
                    let _ = write_config(&self.config, &self.config_path);
                }
            }
            EditorMessage::Key(id) => {
                let _ = self.keyboard.press(id, &mut self.hex, &mut self.hex_cursor);
                if let Some(slot) = self.focus_slot {
                    let _ = self.draft.set_hex(slot, &self.hex);
                }
                if matches!(id, icedcoffee_core::KeyId::Hide) {
                    self.keyboard_toggle = false;
                }
            }
            EditorMessage::ToggleKeyboard => {
                self.keyboard_toggle = !self.keyboard_toggle;
            }
        }
        Task::none()
    }

    fn view(&self) -> Element<'_, EditorMessage> {
        let names: Vec<String> = builtin_names().iter().map(|s| (*s).to_string()).collect();
        let mut controls = Column::new().spacing(6);
        controls = controls.push(pick_list(names, None::<String>, EditorMessage::PickBuiltin));
        for &slot in SLOTS {
            let label = format!("{slot:?}");
            controls = controls.push(button(text(label)).on_press(EditorMessage::PickSlot(slot)));
        }
        let hex = text_input("hex", &self.hex).on_input(EditorMessage::HexInput);
        let preview_readings = Readings {
            now_unix: 0,
            offset_min: 0,
            cpu: Some(12.0),
            mem: None,
            bat: None,
            net: None,
            title: "Preview".into(),
            workspaces: vec![],
            commands: Default::default(),
            notification_count: 0,
        };
        let model = render_bar(&self.config, &preview_readings).unwrap_or_else(|_| {
            icedcoffee_core::BarModel {
                left: Vec::new(),
                center: Vec::new(),
                right: Vec::new(),
            }
        });
        let preview = text(format!(
            "preview left {} center {} right {}",
            model.left.len(),
            model.center.len(),
            model.right.len()
        ));
        let mut col = column![
            text("Theme editor"),
            scrollable(controls.height(Length::Fixed(200.0))),
            hex,
            row![
                button(text("square")).on_press(EditorMessage::Square),
                button(text("rounded")).on_press(EditorMessage::Rounded),
                button(text("save")).on_press(EditorMessage::Save),
                button(text("keyboard")).on_press(EditorMessage::ToggleKeyboard),
            ]
            .spacing(6),
            preview,
        ]
        .spacing(8)
        .padding(12);
        if self.keyboard_toggle
            || icedcoffee_core::keyboard_visible(
                self.config.keyboard.mode,
                self.touch_ui,
                self.focus_slot.is_some(),
                self.keyboard_toggle,
            )
        {
            col = col.push(keyboard_panel(self));
        }
        container(col)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}

fn slot_hex(theme: &AppTheme, slot: ColorSlot) -> String {
    let c = match slot {
        ColorSlot::Bar => theme.bar,
        ColorSlot::Text => theme.text,
        ColorSlot::Muted => theme.muted,
        ColorSlot::Accent => theme.accent,
        ColorSlot::Urgent => theme.urgent,
        ColorSlot::Border => theme.border,
        ColorSlot::Hover => theme.hover,
        ColorSlot::Input => theme.input,
        ColorSlot::Keyboard => theme.keyboard,
        ColorSlot::Key => theme.key,
    };
    format!(
        "#{:02x}{:02x}{:02x}",
        (c.r * 255.0) as u8,
        (c.g * 255.0) as u8,
        (c.b * 255.0) as u8
    )
}

fn keyboard_panel(state: &EditorState) -> Element<'_, EditorMessage> {
    let mut col = Column::new();
    for krow in state.keyboard.rows() {
        let mut r = Row::new();
        for key in krow {
            r = r.push(button(text(key.label.clone())).on_press(EditorMessage::Key(key.id)));
        }
        col = col.push(r);
    }
    col.into()
}
