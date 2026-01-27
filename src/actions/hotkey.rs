use anyhow::Result;
use enigo::{Direction, Enigo, Key, Keyboard, Settings};

pub fn run_hotkey(keys: &str) -> Result<()> {
    let mut enigo = Enigo::new(&Settings::default())?;

    let parts: Vec<&str> = keys.split('+').map(|s| s.trim()).collect();

    let mut modifiers = Vec::new();
    let mut key_char = None;

    for part in &parts {
        match part.to_lowercase().as_str() {
            "cmd" | "command" | "super" | "meta" => modifiers.push(Key::Meta),
            "ctrl" | "control" => modifiers.push(Key::Control),
            "alt" | "option" => modifiers.push(Key::Alt),
            "shift" => modifiers.push(Key::Shift),
            s if s.len() == 1 => {
                key_char = s.chars().next();
            }
            s => {
                // Try to parse as function key or special key
                if let Some(k) = parse_special_key(s) {
                    // For special keys, press modifiers, key, release
                    for m in &modifiers {
                        enigo.key(*m, Direction::Press)?;
                    }
                    enigo.key(k, Direction::Click)?;
                    for m in modifiers.iter().rev() {
                        enigo.key(*m, Direction::Release)?;
                    }
                    return Ok(());
                }
            }
        }
    }

    // Press modifiers
    for m in &modifiers {
        enigo.key(*m, Direction::Press)?;
    }

    // Press the main key
    if let Some(c) = key_char {
        enigo.key(Key::Unicode(c), Direction::Click)?;
    }

    // Release modifiers in reverse order
    for m in modifiers.iter().rev() {
        enigo.key(*m, Direction::Release)?;
    }

    Ok(())
}

fn parse_special_key(s: &str) -> Option<Key> {
    match s.to_lowercase().as_str() {
        "f1" => Some(Key::F1),
        "f2" => Some(Key::F2),
        "f3" => Some(Key::F3),
        "f4" => Some(Key::F4),
        "f5" => Some(Key::F5),
        "f6" => Some(Key::F6),
        "f7" => Some(Key::F7),
        "f8" => Some(Key::F8),
        "f9" => Some(Key::F9),
        "f10" => Some(Key::F10),
        "f11" => Some(Key::F11),
        "f12" => Some(Key::F12),
        "enter" | "return" => Some(Key::Return),
        "tab" => Some(Key::Tab),
        "space" => Some(Key::Space),
        "backspace" => Some(Key::Backspace),
        "delete" => Some(Key::Delete),
        "escape" | "esc" => Some(Key::Escape),
        "up" => Some(Key::UpArrow),
        "down" => Some(Key::DownArrow),
        "left" => Some(Key::LeftArrow),
        "right" => Some(Key::RightArrow),
        "home" => Some(Key::Home),
        "end" => Some(Key::End),
        "pageup" => Some(Key::PageUp),
        "pagedown" => Some(Key::PageDown),
        _ => None,
    }
}
