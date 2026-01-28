use crate::actions::execute_actions;
use crate::config::{load_config, ButtonConfig, Config};
use crate::device::{ButtonRenderer, Device};
use anyhow::Result;
use signal_hook::consts::{SIGHUP, SIGINT, SIGTERM};
use signal_hook_tokio::Signals;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::mpsc;

pub fn pid_file_path() -> PathBuf {
    dirs::runtime_dir()
        .unwrap_or_else(std::env::temp_dir)
        .join("deck.pid")
}

fn write_pid_file() -> Result<()> {
    let path = pid_file_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&path, std::process::id().to_string())?;
    Ok(())
}

fn remove_pid_file() {
    let _ = std::fs::remove_file(pid_file_path());
}

pub async fn run_daemon() -> Result<()> {
    let config = load_config()?;
    println!("Loaded config with {} buttons", config.buttons.len());

    let mut device = Device::connect(config.settings.device_serial.as_deref())?;
    println!(
        "Connected to Stream Deck ({} keys, {}x{})",
        device.key_count(),
        device.key_columns(),
        device.key_rows()
    );

    device.set_brightness(config.settings.brightness)?;

    let renderer = ButtonRenderer::new(device.image_size());
    let mut button_map = render_buttons(&mut device, &config, &renderer)?;

    // Toggle states
    let mut toggle_states: HashMap<u8, bool> = HashMap::new();
    for (&key, btn) in &button_map {
        if btn.toggle.is_some() {
            toggle_states.insert(key, false);
        }
    }

    // Track previously pressed buttons to detect edges
    let mut prev_pressed: HashSet<u8> = HashSet::new();

    // Write PID file for reload command
    if let Err(e) = write_pid_file() {
        eprintln!("Warning: failed to write PID file: {}", e);
    }

    // Signal handling
    let mut signals = Signals::new([SIGINT, SIGTERM, SIGHUP])?;
    let (reload_tx, mut reload_rx) = mpsc::channel::<()>(1);

    let shutdown_flag = Arc::new(AtomicBool::new(false));
    let shutdown_flag_clone = shutdown_flag.clone();

    // Signal handler task
    tokio::spawn(async move {
        use futures::StreamExt;
        while let Some(signal) = signals.next().await {
            match signal {
                SIGHUP => {
                    println!("\nReceived SIGHUP, reloading config...");
                    let _ = reload_tx.send(()).await;
                }
                SIGINT | SIGTERM => {
                    println!("\nShutting down...");
                    shutdown_flag_clone.store(true, Ordering::SeqCst);
                    break;
                }
                _ => {}
            }
        }
    });

    println!("Daemon running. Press Ctrl+C to exit, send SIGHUP to reload.");

    loop {
        tokio::select! {
            result = reload_rx.recv() => {
                if result.is_none() {
                    // Channel closed, sender dropped (shutdown in progress)
                    break;
                }
                match load_config() {
                    Ok(new_config) => {
                        device.set_brightness(new_config.settings.brightness)?;
                        button_map = render_buttons(&mut device, &new_config, &renderer)?;

                        // Reset toggle states for new buttons
                        toggle_states.clear();
                        for (&key, btn) in &button_map {
                            if btn.toggle.is_some() {
                                toggle_states.insert(key, false);
                            }
                        }

                        println!("Config reloaded with {} buttons", new_config.buttons.len());
                    }
                    Err(e) => {
                        eprintln!("Failed to reload config: {}", e);
                    }
                }
            }
            _ = tokio::time::sleep(Duration::from_millis(50)) => {
                if shutdown_flag.load(Ordering::SeqCst) {
                    break;
                }

                // Read button presses
                match device.read_buttons(Some(Duration::from_millis(50))) {
                    Ok(currently_pressed) => {
                        let pressed_set: HashSet<u8> = currently_pressed.into_iter().collect();

                        // Only trigger on newly pressed buttons (rising edge)
                        for &key in &pressed_set {
                            if prev_pressed.contains(&key) {
                                continue; // Already was pressed, skip
                            }

                            if let Some(btn) = button_map.get(&key) {
                                println!("Button {} pressed", key);

                                // Handle toggle
                                if let Some(ref toggle) = btn.toggle {
                                    let state = toggle_states.entry(key).or_insert(false);
                                    *state = !*state;

                                    let toggle_state = if *state {
                                        &toggle.on
                                    } else {
                                        &toggle.off
                                    };

                                    if let Ok(img) = renderer.render(
                                        toggle_state.label.as_deref(),
                                        toggle_state.icon.as_deref(),
                                        toggle_state.color.as_deref(),
                                    ) {
                                        let _ = device.set_button_image(key, &img);
                                        let _ = device.flush();
                                    }
                                }

                                // Execute actions
                                if let Err(e) = execute_actions(&btn.actions) {
                                    eprintln!("Error executing action for button {}: {}", key, e);
                                }
                            }
                        }

                        prev_pressed = pressed_set;
                    }
                    Err(e) => {
                        // Check if it's a timeout/no-data error (expected)
                        if !is_expected_read_error(&e) {
                            eprintln!("Error reading buttons: {}", e);
                        }
                    }
                }
            }
        }
    }

    device.clear_all()?;
    remove_pid_file();
    println!("Goodbye!");
    Ok(())
}

fn is_expected_read_error(e: &anyhow::Error) -> bool {
    // Check for StreamDeckError::NoData or timeout errors
    let msg = e.to_string();
    msg.contains("NoData") || msg.contains("Timeout") || msg.contains("timeout")
}

fn render_buttons(
    device: &mut Device,
    config: &Config,
    renderer: &ButtonRenderer,
) -> Result<HashMap<u8, ButtonConfig>> {
    let mut button_map = HashMap::new();
    let cols = device.key_columns();
    let key_count = device.key_count();

    // Clear all first
    device.clear_all()?;

    for btn in &config.buttons {
        let key = match btn.resolved_index(cols) {
            Some(k) => k,
            None => {
                eprintln!("Warning: button has no index or row/col specified, skipping");
                continue;
            }
        };

        if key >= key_count {
            eprintln!(
                "Warning: button index {} exceeds device capacity ({})",
                key, key_count
            );
            continue;
        }

        let (label, icon, color) = if let Some(ref toggle) = btn.toggle {
            (
                toggle.off.label.as_deref(),
                toggle.off.icon.as_deref(),
                toggle.off.color.as_deref(),
            )
        } else {
            (
                btn.label.as_deref(),
                btn.icon.as_deref(),
                btn.color.as_deref(),
            )
        };

        let img = renderer.render(label, icon, color)?;
        device.set_button_image(key, &img)?;

        button_map.insert(key, btn.clone());
    }

    device.flush()?;

    Ok(button_map)
}
