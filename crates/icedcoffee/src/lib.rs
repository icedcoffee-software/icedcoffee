//! icedcoffee shell library.

#![allow(
    clippy::result_unit_err,
    clippy::too_many_arguments,
    clippy::collapsible_if
)]

pub mod cli;
pub mod config_io;
pub mod dbus_notify;
pub mod desktop;
pub mod editor_app;
pub mod ipc_client;
pub mod ipc_notify;
pub mod ipc_server;
pub mod paths;
pub mod readings;
pub mod shell;
pub mod spawn;
pub mod ui;
pub mod uid;
pub mod workspace;

#[cfg(test)]
mod tests;
