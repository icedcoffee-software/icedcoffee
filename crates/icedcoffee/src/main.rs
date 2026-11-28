//! icedcoffee binary entry.

use clap::Parser;
use icedcoffee::cli::{Cli, Commands};
use icedcoffee::config_io::{check_config_path, resolve_config_path};
use icedcoffee::ipc_client;
use icedcoffee::ipc_notify::format_notify_line;
use icedcoffee_core::DEFAULT_TOML;
use tracing_subscriber::EnvFilter;

fn main() {
    // SAFETY: set before threads start so tiny-skia is selected
    unsafe {
        std::env::set_var("ICED_BACKEND", "tiny-skia");
    }
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("warn")),
        )
        .init();
    let cli = Cli::parse();
    let code = match cli.command.as_ref() {
        None | Some(Commands::Run) => {
            if let Err(e) = icedcoffee::shell::run(cli.config.as_deref()) {
                eprintln!("{e}");
                1
            } else {
                0
            }
        }
        Some(Commands::Editor) => match icedcoffee::editor_app::run(cli.config.as_deref()) {
            Ok(()) => 0,
            Err(e) => {
                eprintln!("{e}");
                1
            }
        },
        Some(Commands::Check) => {
            let path = resolve_config_path(cli.config.as_deref());
            match check_config_path(&path) {
                Ok(()) => {
                    println!("config ok");
                    0
                }
                Err(e) => {
                    println!("{e}");
                    1
                }
            }
        }
        Some(Commands::DefaultConfig) => {
            print!("{DEFAULT_TOML}");
            0
        }
        Some(Commands::Launcher) => ipc_one("toggle-launcher"),
        Some(Commands::Keyboard) => ipc_one("toggle-keyboard"),
        Some(Commands::Notify { app, summary, body }) => {
            match format_notify_line(app, summary, body) {
                Ok(line) => ipc_one(&line),
                Err(_) => 1,
            }
        }
        Some(Commands::Reload) => ipc_one("reload"),
        Some(Commands::Quit) => ipc_one("quit"),
    };
    std::process::exit(code);
}

fn ipc_one(line: &str) -> i32 {
    match ipc_client::send_line(line) {
        Ok(()) => 0,
        Err(_) => 1,
    }
}
