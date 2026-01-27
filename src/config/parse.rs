use anyhow::{anyhow, Result};
use kdl::{KdlDocument, KdlNode, KdlValue};

#[derive(Debug, Clone, Default)]
pub struct Config {
    pub settings: Settings,
    pub buttons: Vec<ButtonConfig>,
}

#[derive(Debug, Clone)]
pub struct Settings {
    pub brightness: u8,
    pub device_serial: Option<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            brightness: 80,
            device_serial: None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ButtonConfig {
    pub index: Option<u8>,
    pub row: Option<u8>,
    pub col: Option<u8>,
    pub label: Option<String>,
    pub icon: Option<String>,
    pub color: Option<String>,
    pub actions: Vec<Action>,
    pub toggle: Option<ToggleConfig>,
}

impl ButtonConfig {
    pub fn resolved_index(&self, columns: u8) -> Option<u8> {
        if let Some(idx) = self.index {
            Some(idx)
        } else if let (Some(row), Some(col)) = (self.row, self.col) {
            Some(row.saturating_mul(columns).saturating_add(col))
        } else {
            None
        }
    }
}

#[derive(Debug, Clone)]
pub struct ToggleConfig {
    pub on: ToggleState,
    pub off: ToggleState,
}

#[derive(Debug, Clone, Default)]
pub struct ToggleState {
    pub label: Option<String>,
    pub color: Option<String>,
    pub icon: Option<String>,
}

#[derive(Debug, Clone)]
pub enum Action {
    Exec(String),
    Hotkey(String),
    Open(String),
}

pub fn parse_config(content: &str) -> Result<Config> {
    let doc: KdlDocument = content.parse()?;
    let mut config = Config::default();

    for node in doc.nodes() {
        match node.name().value() {
            "settings" => {
                config.settings = parse_settings(node)?;
            }
            "buttons" => {
                config.buttons = parse_buttons(node)?;
            }
            other => {
                eprintln!("Warning: unknown config node '{}', ignoring", other);
            }
        }
    }

    Ok(config)
}

fn parse_settings(node: &KdlNode) -> Result<Settings> {
    let mut settings = Settings::default();

    if let Some(children) = node.children() {
        for child in children.nodes() {
            match child.name().value() {
                "brightness" => {
                    if let Some(val) = child.entries().first()
                        && let Some(n) = get_i64_value_from_entry(val)
                    {
                        settings.brightness = n.clamp(0, 100) as u8;
                    }
                }
                "device" => {
                    for entry in child.entries() {
                        if entry.name().is_some_and(|n| n.value() == "serial")
                            && let Some(s) = entry.value().as_string()
                        {
                            settings.device_serial = Some(s.to_string());
                        }
                    }
                }
                other => {
                    eprintln!("Warning: unknown setting '{}', ignoring", other);
                }
            }
        }
    }

    Ok(settings)
}

fn get_i64_value_from_entry(entry: &kdl::KdlEntry) -> Option<i64> {
    match entry.value() {
        KdlValue::Integer(i) => Some(*i as i64),
        _ => None,
    }
}

fn parse_buttons(node: &KdlNode) -> Result<Vec<ButtonConfig>> {
    let mut buttons = Vec::new();

    if let Some(children) = node.children() {
        for child in children.nodes() {
            if child.name().value() == "button" {
                buttons.push(parse_button(child)?);
            } else {
                eprintln!(
                    "Warning: unknown node '{}' in buttons block, ignoring",
                    child.name().value()
                );
            }
        }
    }

    Ok(buttons)
}

fn parse_button(node: &KdlNode) -> Result<ButtonConfig> {
    let mut button = ButtonConfig {
        index: None,
        row: None,
        col: None,
        label: None,
        icon: None,
        color: None,
        actions: Vec::new(),
        toggle: None,
    };

    // Parse index or row/col from entries
    for entry in node.entries() {
        match entry.name().map(|n| n.value()) {
            None => {
                // Positional argument is index
                if let Some(n) = get_i64_value_from_entry(entry) {
                    if !(0..=255).contains(&n) {
                        return Err(anyhow!("Button index {} out of range (0-255)", n));
                    }
                    button.index = Some(n as u8);
                }
            }
            Some("row") => {
                if let Some(n) = get_i64_value_from_entry(entry) {
                    if !(0..=255).contains(&n) {
                        return Err(anyhow!("Row {} out of range (0-255)", n));
                    }
                    button.row = Some(n as u8);
                }
            }
            Some("col") => {
                if let Some(n) = get_i64_value_from_entry(entry) {
                    if !(0..=255).contains(&n) {
                        return Err(anyhow!("Column {} out of range (0-255)", n));
                    }
                    button.col = Some(n as u8);
                }
            }
            Some(other) => {
                eprintln!("Warning: unknown button attribute '{}', ignoring", other);
            }
        }
    }

    // Parse children
    if let Some(children) = node.children() {
        for child in children.nodes() {
            match child.name().value() {
                "label" => {
                    button.label = get_string_value(child);
                }
                "icon" => {
                    button.icon = get_string_value(child);
                }
                "color" => {
                    button.color = get_string_value(child);
                }
                "exec" => {
                    if let Some(cmd) = get_string_value(child) {
                        button.actions.push(Action::Exec(cmd));
                    }
                }
                "hotkey" => {
                    if let Some(keys) = get_string_value(child) {
                        button.actions.push(Action::Hotkey(keys));
                    }
                }
                "open" => {
                    if let Some(target) = get_string_value(child) {
                        button.actions.push(Action::Open(target));
                    }
                }
                "actions" => {
                    button.actions.extend(parse_actions(child)?);
                }
                "toggle" => {
                    button.toggle = Some(parse_toggle(child)?);
                }
                other => {
                    eprintln!("Warning: unknown button property '{}', ignoring", other);
                }
            }
        }
    }

    Ok(button)
}

fn parse_actions(node: &KdlNode) -> Result<Vec<Action>> {
    let mut actions = Vec::new();

    if let Some(children) = node.children() {
        for child in children.nodes() {
            match child.name().value() {
                "exec" => {
                    if let Some(cmd) = get_string_value(child) {
                        actions.push(Action::Exec(cmd));
                    }
                }
                "hotkey" => {
                    if let Some(keys) = get_string_value(child) {
                        actions.push(Action::Hotkey(keys));
                    }
                }
                "open" => {
                    if let Some(target) = get_string_value(child) {
                        actions.push(Action::Open(target));
                    }
                }
                other => {
                    eprintln!("Warning: unknown action '{}', ignoring", other);
                }
            }
        }
    }

    Ok(actions)
}

fn parse_toggle(node: &KdlNode) -> Result<ToggleConfig> {
    let mut on = ToggleState::default();
    let mut off = ToggleState::default();

    if let Some(children) = node.children() {
        for child in children.nodes() {
            match child.name().value() {
                "on" => on = parse_toggle_state(child)?,
                "off" => off = parse_toggle_state(child)?,
                other => {
                    eprintln!("Warning: unknown toggle state '{}', ignoring", other);
                }
            }
        }
    }

    Ok(ToggleConfig { on, off })
}

fn parse_toggle_state(node: &KdlNode) -> Result<ToggleState> {
    let mut state = ToggleState::default();

    if let Some(children) = node.children() {
        for child in children.nodes() {
            match child.name().value() {
                "label" => state.label = get_string_value(child),
                "color" => state.color = get_string_value(child),
                "icon" => state.icon = get_string_value(child),
                other => {
                    eprintln!(
                        "Warning: unknown toggle state property '{}', ignoring",
                        other
                    );
                }
            }
        }
    }

    Ok(state)
}

fn get_string_value(node: &KdlNode) -> Option<String> {
    node.entries()
        .first()
        .and_then(|e| e.value().as_string())
        .map(|s| s.to_string())
}
