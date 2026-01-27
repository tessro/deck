mod parse;

pub use parse::*;

use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

pub fn config_path() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("deck")
        .join("config.kdl")
}

pub fn load_config() -> Result<Config> {
    let path = config_path();
    load_config_from(&path)
}

pub fn load_config_from(path: &Path) -> Result<Config> {
    let content = std::fs::read_to_string(path)
        .with_context(|| format!("Failed to read config file: {}", path.display()))?;
    parse_config(&content).with_context(|| format!("Failed to parse config: {}", path.display()))
}

pub fn example_config() -> &'static str {
    r##"settings {
    brightness 80
}

buttons {
    button 0 {
        label "Terminal"
        color "#4ecca3"
        exec "open -a Terminal"
    }

    button 1 {
        label "Browser"
        color "#3498db"
        open "https://github.com"
    }

    button 2 {
        label "Screenshot"
        color "#e94560"
        hotkey "Cmd+Shift+4"
    }

    button 3 {
        label "Dev"
        color "#9b59b6"
        actions {
            exec "open -a 'Visual Studio Code'"
            open "http://localhost:3000"
        }
    }
}
"##
}
