mod actions;
mod config;
mod daemon;
mod device;

use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "deck")]
#[command(about = "Stream Deck CLI tool")]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Start the daemon (default)
    Run,
    /// List connected Stream Deck devices
    List,
    /// Validate config file
    Check,
    /// Set brightness (0-100)
    Brightness {
        #[arg(value_parser = clap::value_parser!(u8).range(0..=100))]
        level: u8,
    },
    /// Clear all buttons
    Reset,
    /// Signal running daemon to reload config
    Reload,
    /// Generate example config
    Init,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        None | Some(Commands::Run) => cmd_run().await,
        Some(Commands::List) => cmd_list(),
        Some(Commands::Check) => cmd_check(),
        Some(Commands::Brightness { level }) => cmd_brightness(level),
        Some(Commands::Reset) => cmd_reset(),
        Some(Commands::Reload) => cmd_reload(),
        Some(Commands::Init) => cmd_init(),
    }
}

async fn cmd_run() -> Result<()> {
    daemon::run_daemon().await
}

fn cmd_list() -> Result<()> {
    let devices = device::list_devices()?;

    if devices.is_empty() {
        println!("No Stream Deck devices found.");
        return Ok(());
    }

    println!("Found {} device(s):\n", devices.len());
    for dev in devices {
        println!("  {} ({})", dev.kind, dev.serial);
        println!(
            "    Keys: {} ({}x{})",
            dev.key_count, dev.key_columns, dev.key_rows
        );
        println!();
    }

    Ok(())
}

fn cmd_check() -> Result<()> {
    let path = config::config_path();
    println!("Checking config: {}", path.display());

    match config::load_config() {
        Ok(cfg) => {
            println!("Config is valid.");
            println!("  Brightness: {}", cfg.settings.brightness);
            if let Some(ref serial) = cfg.settings.device_serial {
                println!("  Device serial: {}", serial);
            }
            println!("  Buttons: {}", cfg.buttons.len());

            for btn in &cfg.buttons {
                let key_desc = if let Some(idx) = btn.index {
                    format!("index {}", idx)
                } else if let (Some(row), Some(col)) = (btn.row, btn.col) {
                    format!("row {} col {}", row, col)
                } else {
                    "unspecified".to_string()
                };

                let label = btn.label.as_deref().unwrap_or("(no label)");
                println!("    - {}: {}", key_desc, label);
            }
            Ok(())
        }
        Err(e) => {
            eprintln!("Config error: {}", e);
            std::process::exit(1);
        }
    }
}

fn cmd_brightness(level: u8) -> Result<()> {
    let config = config::load_config().ok();
    let serial = config.as_ref().and_then(|c| c.settings.device_serial.as_deref());

    let mut device = device::Device::connect(serial)?;
    device.set_brightness(level)?;
    println!("Brightness set to {}", level);
    Ok(())
}

fn cmd_reset() -> Result<()> {
    let config = config::load_config().ok();
    let serial = config.as_ref().and_then(|c| c.settings.device_serial.as_deref());

    let mut device = device::Device::connect(serial)?;
    device.clear_all()?;
    println!("All buttons cleared.");
    Ok(())
}

fn cmd_reload() -> Result<()> {
    use std::fs;

    let pid_path = crate::daemon::pid_file_path();

    if pid_path.exists() {
        let pid_str = fs::read_to_string(&pid_path)?;
        let pid: i32 = pid_str.trim().parse()?;

        let result = unsafe { libc::kill(pid, libc::SIGHUP) };
        if result == 0 {
            println!("Sent reload signal to daemon (PID {})", pid);
        } else {
            let err = std::io::Error::last_os_error();
            eprintln!("Failed to signal daemon (PID {}): {}", pid, err);
            eprintln!("The daemon may have exited. Removing stale PID file.");
            let _ = fs::remove_file(&pid_path);
        }
    } else {
        eprintln!("No PID file found at: {}", pid_path.display());
        eprintln!("Is the daemon running? Try: pkill -HUP deck");
    }

    Ok(())
}

fn cmd_init() -> Result<()> {
    let config_path = config::config_path();
    let config_dir = config_path
        .parent()
        .ok_or_else(|| anyhow::anyhow!("Invalid config path: {}", config_path.display()))?;

    if config_path.exists() {
        eprintln!("Config already exists: {}", config_path.display());
        eprintln!("Remove it first if you want to regenerate.");
        std::process::exit(1);
    }

    std::fs::create_dir_all(config_dir)?;
    std::fs::write(&config_path, config::example_config())?;
    println!("Created example config: {}", config_path.display());
    Ok(())
}
