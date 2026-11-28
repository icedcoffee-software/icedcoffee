# Architecture

icedcoffee is a Cargo workspace with three crates.

## `icedcoffee-core`

Pure logic for config parsing, layout, bar model, launcher ranking, notifications, touch policy, themes, IPC line parsing, power actions, and `/proc` sample helpers.
This crate never opens a display or socket.

## `icedcoffee-platform`

Session detection from `WAYLAND_DISPLAY` and `DISPLAY`, plus protocol parsers for EWMH atoms, struts, Hyprland JSON, virtual keys, and libinput device lists.
Unit tests feed recorded bytes only. Nothing connects to a live display during tests.

## `icedcoffee`

The binary links iced with the tiny-skia backend. It renders the bar and overlays, serves Freedesktop notifications over DBus, listens on a Unix IPC socket, and talks to X11 or Wayland as needed.

The shell opens one undecorated transparent window through iced on both X11 and Wayland.
On X11 it sets the dock window type and `_NET_WM_STRUT_PARTIAL` so other windows leave room for the bar.
Wayland uses the same iced window. Exclusive zone protocols are not linked, because the current layer shell crate does not build against this iced release.

A one second sampler tick refreshes CPU, memory, network, and battery readings from `/proc` and sysfs.
The touch `Tracker` in core turns pointer samples into tap, long press, swipe, and double tap gestures for the shell.

Data flows from config and platform parsers into core models, then the shell draws them each frame.