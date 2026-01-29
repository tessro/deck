use anyhow::Result;
use enigo::{Direction, Enigo, Key, Keyboard, Settings};
use std::thread;
use std::time::Duration;

pub fn run_hotkey(keys: &str) -> Result<()> {
    let mut enigo = Enigo::new(&Settings::default())?;

    // Split on comma for key sequences (e.g., "C-t,w")
    let steps: Vec<&str> = keys.split(',').map(|s| s.trim()).collect();

    for (i, step) in steps.iter().enumerate() {
        if i > 0 {
            thread::sleep(Duration::from_millis(100));
        }
        run_single_hotkey(&mut enigo, step)?;
    }

    Ok(())
}

fn run_single_hotkey(enigo: &mut Enigo, keys: &str) -> Result<()> {
    let (modifiers, main_key) = parse_chord(keys);
    eprintln!("hotkey: {:?} modifiers={:?} key={:?}", keys, modifiers, main_key);

    // Press modifiers
    for m in &modifiers {
        enigo.key(*m, Direction::Press)?;
    }

    // Press the main key
    if let Some(k) = main_key {
        enigo.key(k, Direction::Click)?;
    }

    // Release modifiers in reverse order
    for m in modifiers.iter().rev() {
        enigo.key(*m, Direction::Release)?;
    }

    Ok(())
}

fn parse_chord(keys: &str) -> (Vec<Key>, Option<Key>) {
    // Support both "C-t" (hyphen) and "Ctrl+t" (plus) formats
    let parts: Vec<&str> = if keys.contains('+') {
        keys.split('+').map(|s| s.trim()).collect()
    } else {
        keys.split('-').collect()
    };

    if parts.len() == 1 {
        // No separator, just a key (e.g., "w")
        return (vec![], parse_key(parts[0]));
    }

    // Everything except last is a modifier, last is the key
    let (mod_parts, key_part) = parts.split_at(parts.len() - 1);

    let modifiers = mod_parts
        .iter()
        .filter_map(|&p| parse_modifier(p))
        .collect();

    let main_key = parse_key(key_part[0]);

    (modifiers, main_key)
}

fn parse_modifier(s: &str) -> Option<Key> {
    match s.to_uppercase().as_str() {
        "C" | "CTRL" | "CONTROL" => Some(Key::Control),
        "M" | "ALT" | "OPTION" => Some(Key::Alt),
        "S" | "SHIFT" => Some(Key::Shift),
        "CMD" | "COMMAND" | "SUPER" | "META" => Some(Key::Meta),
        _ => None,
    }
}

fn parse_key(s: &str) -> Option<Key> {
    if s.len() == 1 {
        return Some(Key::Unicode(s.chars().next().unwrap()));
    }
    parse_special_key(s)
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
