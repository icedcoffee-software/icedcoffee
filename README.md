# icedcoffee

icedcoffee is a status bar, notification daemon, application launcher, dock, and on screen keyboard for X11 and Wayland.
It is a Rust program using iced with the tiny-skia software renderer.

## Build

Rust stable. `cargo build --release`. Binary `target/release/icedcoffee`.

## Use

Pass `--config PATH` to override the config file.

- `icedcoffee` starts the bar when no subcommand is given.
- `icedcoffee run` starts the bar and overlays.
- `icedcoffee editor` opens the theme editor.
- `icedcoffee check` validates the config file.
- `icedcoffee default-config` prints the built-in defaults to stdout.
- `icedcoffee launcher` toggles the launcher from the CLI.
- `icedcoffee keyboard` toggles the on screen keyboard from the CLI.
- `icedcoffee notify APP SUMMARY BODY` enqueues a test notification.
- `icedcoffee reload` reloads config through the IPC socket.
- `icedcoffee quit` stops the running instance.

Default config path is `~/.config/icedcoffee/config.toml`. Run `icedcoffee default-config` to seed a new file.

## Themes

Built-in themes: `windows`, `windows-dark`, `windows-classic`, `nord`, `catppuccin`, `gruvbox`, `tokyo`, `glass`, `coffee`.
See [docs/theming.md](docs/theming.md) and `icedcoffee editor`.

## Documentation

- [docs/configuration.md](docs/configuration.md)
- [docs/theming.md](docs/theming.md)
- [docs/architecture.md](docs/architecture.md)
- [docs/security.md](docs/security.md)

## License

MIT. See [LICENSE](LICENSE).