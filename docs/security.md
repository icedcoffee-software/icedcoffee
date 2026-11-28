# Security

icedcoffee favors explicit argv lists and local-only control channels.

## Command execution

`[[command]].argv` and launcher `Exec` fields are split into tokens and executed without a shell.
Basenames such as `sh`, `bash`, `dash`, `zsh`, `fish`, `ksh`, `csh`, `tcsh`, and `busybox` are rejected.
Wrappers like `env`, `nice`, `nohup`, `timeout`, `stdbuf`, `ionice`, `setsid`, and `watch` are rejected when they would run a shell or `-c`.

## IPC

The socket lives under `$XDG_RUNTIME_DIR/icedcoffee/ipc.sock`, or `/run/user/UID/icedcoffee/ipc.sock`.
The parent directory is created with mode `0700` and the socket with mode `0600`.

Supported opcodes reload config, quit, toggle UI pieces, open the editor, or push a notify triple.
Opcodes such as `inject`, `type`, and `exec` are unknown and return an error.
No IPC line requests key injection.

## Notifications

Freedesktop actions are stored as labels only. Selecting an action does not spawn a process from icedcoffee.
Summary and body text are filtered to safe characters and length limits. Markup is not interpreted.

## Config and themes

Config files larger than 256 KiB are refused.
Theme files loaded in the editor are capped at 64 KiB.

Custom theme saves use confined paths under the config `themes/` directory. Parent `..` segments and absolute paths are rejected.

## Desktop entries

Launcher `Exec` parsing implements common field codes.
`%i` expands to `--icon` and the icon name when present.
`%c` inserts the application name.
`%k` inserts the desktop file path.
`%%` inserts a literal percent sign.
Codes that need file or URL selection without user input are dropped.

## Command modules

`interval_ms` must be at least 250.
`timeout_ms` must be between 100 and 30000.
Command stdout is sanitized to a single short line before it appears on the bar.