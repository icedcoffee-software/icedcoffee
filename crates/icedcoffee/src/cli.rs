//! Command line interface.

use std::path::PathBuf;

use clap::{Parser, Subcommand};

/// icedcoffee status bar and overlays.
#[derive(Debug, Parser)]
#[command(name = "icedcoffee", version, about = "Status bar and touch shell")]
pub struct Cli {
    /// Config file path.
    #[arg(long, global = true)]
    pub config: Option<PathBuf>,
    #[command(subcommand)]
    pub command: Option<Commands>,
}

/// Subcommands.
#[derive(Debug, Subcommand)]
pub enum Commands {
    /// Start the shell.
    Run,
    /// Theme customizer window.
    Editor,
    /// Validate configuration.
    Check,
    /// Print default configuration.
    DefaultConfig,
    /// Toggle the launcher.
    Launcher,
    /// Toggle the on-screen keyboard.
    Keyboard,
    /// Send a test notification.
    Notify {
        /// Sending application name.
        app: String,
        /// Notification summary.
        summary: String,
        /// Notification body.
        body: String,
    },
    /// Reload configuration.
    Reload,
    /// Quit the running shell.
    Quit,
}
