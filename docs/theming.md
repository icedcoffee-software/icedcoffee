# Theming

Set `theme.name` in config to pick the active palette.

## Built-in themes

- `windows` uses a light Fluent-like gray bar with blue accent.
- `windows-dark` inverts that palette for dark desktops.
- `windows-classic` uses square corners and classic gray chrome.
- `nord` applies the Nord frost and snow colors.
- `catppuccin` follows Catppuccin Mocha accents.
- `gruvbox` uses warm Gruvbox dark tones.
- `tokyo` follows Tokyo Night storm hues.
- `glass` enables the glass flag with low opacity and soft borders.
- `coffee` is a brown roasted palette matching the project name.

## Custom theme files

Non built-in names must match `^[a-z0-9-]{1,32}$`. Store files as `~/.config/icedcoffee/themes/NAME.toml`.

Each file defines:

- `name`
- `radius` corner radius up to 32
- `opacity` from 0.15 to 1.0
- `glass` boolean
- `font_size` base size
- `[colors]` with hex fields `bar`, `text`, `muted`, `accent`, `urgent`, `border`, `hover`, `input`, `keyboard`, `key`

The editor only writes inside the config `themes/` directory and rejects paths that escape it.

## Editor

Run `icedcoffee editor` or send the `show-editor` IPC opcode while the bar is running.
The editor adjusts colors, radius, opacity, and the glass flag, then saves a theme file.

## Glass

When `glass` is true, fills use partial alpha and borders stay as a thin hairline.
A compositor may blur content behind a transparent window.
icedcoffee does not implement its own blur shader.

## Colors

Hex colors accept `#RRGGBB` or `#RRGGBBAA`. The bar, notifications, launcher, dock, and keyboard surfaces all read from the same theme slots.