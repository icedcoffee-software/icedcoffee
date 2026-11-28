# Configuration

icedcoffee reads a single TOML file. The default path is `~/.config/icedcoffee/config.toml`. Pass `--config PATH` on any subcommand to override it.

Unknown keys are rejected. The file must stay within 256 KiB.

## `[bar]`

- `edge`: `top`, `bottom`, `left`, or `right`. Controls where the bar is placed and how auto hide slides it.
- `thickness`: Bar height or width in pixels, 16 to 128.
- `margin`: Inset from the screen edge, 0 to 64.
- `exclusive`: When true the bar reserves space on the output, usually through a layer shell exclusive zone or X11 strut.
- `auto_hide`: When true the bar hides after the pointer leaves it.
- `auto_hide_ms`: Delay before hide, 1 to 10000.
- `peek`: Visible strip in pixels when hidden, 1 to 8.

## `[dock]`

- `enabled`: Show the dock strip.
- `edge`: Screen edge for the dock, independent of the bar edge.
- `icon`: Icon size in pixels, 32 to 128.
- `pinned`: Desktop file ids or names to keep on the dock.

## `[launcher]`

- `enabled`: Show the launcher module and allow the overlay.
- `max_results`: Result cap, 1 to 50.
- `terminal`: Optional argv prefix for `.desktop` entries with `Terminal=true`, for example `["alacritty", "-e"]`.
- `prompt`: Search field label, up to 32 characters.

## `[notifications]`

- `enabled`: Run the notification daemon side.
- `width`: Panel width, 200 to 800.
- `timeout_ms`: Default popup lifetime, up to 120000.
- `max_visible`: On screen stack size, 1 to 10.
- `history`: Stored notice cap, 1 to 200.
- `gap`: Spacing between popups, 0 to 32.

## `[input]`

- `touch`: `auto`, `on`, or `off`. `auto` enlarges targets when a direct touch device is present.
- `min_target`: Minimum hit size in pixels when touch mode is active, 32 to 96.
- `long_press_ms`: Long press threshold, 150 to 2000.
- `swipe_px`: Swipe distance, 16 to 200.
- `double_tap_ms`: Double tap window, 100 to 800.
- `slop_px`: Movement allowed before a press is cancelled, 1 to 32.

## `[keyboard]`

- `enabled`: Allow the built in on screen keyboard.
- `mode`: `auto`, `always`, or `never`. `auto` needs touch activity and a focused field. `always` needs only a focused field.
- `layout`: `qwerty`, `azerty`, or `dvorak`.
- `system`: When true prefer the compositor or system on screen keyboard instead of the built in keys.
- `height`: Keyboard panel height, 160 to 480.

## `[theme]`

- `name`: Built-in theme id or a custom theme file basename under `themes/` in the config directory.

## `[modules]`

Each value is a token in `left`, `center`, or `right` order.

| Token | Role |
| --- | --- |
| `launcher` | Opens the application launcher |
| `workspaces` | Workspace buttons from the compositor or EWMH |
| `title` | Active window title |
| `clock` | Time label using `[clock].format` |
| `network` | Combined up and down rate |
| `cpu` | CPU use percent |
| `memory` | RAM use percent |
| `battery` | Charge state when present |
| `keyboard` | Toggle the on screen keyboard |
| `notifications` | Notification count and history |
| `power` | Power actions menu |
| `spacer` | Empty gap |
| `text:VALUE` | Static label, up to 64 characters, no newlines |
| `cmd:NAME` | Output of a `[[command]]` entry with the same `name` |

## `[clock]`

- `format`: `strftime` pattern for the clock module, same rules as the core clock formatter.

## `[[command]]`

Repeat this table for each periodic command module.

```toml
[[command]]
name = "vpn"
argv = ["/usr/bin/vpn-status"]
interval_ms = 5000
timeout_ms = 2000
```

- `name`: Lowercase id used as `cmd:name` in `modules`.
- `argv`: Program and arguments as a JSON style string list. The first element is the executable. Shell interpreters and wrapper forms that run a shell are rejected.
- `interval_ms`: How often to run, 250 to 86400000.
- `timeout_ms`: Kill after this many milliseconds, 100 to 30000.

Output is trimmed to one safe line for display.