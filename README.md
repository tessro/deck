# deck

A CLI tool to manage Elgato Stream Deck devices using KDL configuration.

## Installation

```bash
cargo install --path .
```

Or build manually:

```bash
cargo build --release
./target/release/deck --help
```

## Quick Start

1. Generate an example config:
   ```bash
   deck init
   ```

2. Edit the config at `~/.config/deck/config.kdl` (macOS: `~/Library/Application Support/deck/config.kdl`)

3. Run the daemon:
   ```bash
   deck run
   ```

## Commands

| Command | Description |
|---------|-------------|
| `deck run` | Start the daemon (default if no command given) |
| `deck list` | List connected Stream Deck devices |
| `deck check` | Validate config file |
| `deck brightness <0-100>` | Set brightness |
| `deck reset` | Clear all buttons |
| `deck reload` | Signal running daemon to reload config |
| `deck init` | Generate example config |

## Configuration

Config uses [KDL](https://kdl.dev) format. Location:
- macOS: `~/Library/Application Support/deck/config.kdl`
- Linux: `~/.config/deck/config.kdl`

### Basic Example

```kdl
settings {
    brightness 80
    device serial="AL12H1A00001"  // optional, uses first device if omitted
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
}
```

### Button Positioning

By index (0-based, left-to-right, top-to-bottom):
```kdl
button 0 { }
button 5 { }
```

By row/column:
```kdl
button row=0 col=0 { }
button row=1 col=2 { }
```

### Actions

**Run a shell command:**
```kdl
exec "open -a 'Visual Studio Code'"
```

**Open a URL or file:**
```kdl
open "https://github.com"
open "~/Documents/notes.txt"
```

**Send a hotkey:**
```kdl
hotkey "Cmd+Shift+4"
hotkey "Ctrl+Alt+Delete"
```

Supported modifiers: `Cmd`/`Command`/`Meta`, `Ctrl`/`Control`, `Alt`/`Option`, `Shift`

Supported special keys: `F1`-`F12`, `Enter`/`Return`, `Tab`, `Space`, `Backspace`, `Delete`, `Escape`/`Esc`, `Up`, `Down`, `Left`, `Right`, `Home`, `End`, `PageUp`, `PageDown`

### Multiple Actions

```kdl
button 3 {
    label "Dev"
    color "#9b59b6"
    actions {
        exec "open -a 'Visual Studio Code'"
        open "http://localhost:3000"
    }
}
```

### Toggle Buttons

```kdl
button 4 {
    toggle {
        on {
            label "Mic ON"
            color "#4ecca3"
        }
        off {
            label "Mic OFF"
            color "#e94560"
        }
    }
    exec "~/.scripts/toggle-mic.sh"
}
```

### Icons

```kdl
button 5 {
    label "Slack"
    icon "~/.config/deck/icons/slack.png"
    open "/Applications/Slack.app"
}
```

### Colors

Colors use hex format:
```kdl
color "#ff5500"
color "#4ecca3"
```

## Reloading Config

Edit your config, then either:

```bash
deck reload
```

Or send SIGHUP to the daemon:
```bash
pkill -HUP deck
```

## Tips

- Run `deck list` to find your device's serial number
- Run `deck check` to validate config before running the daemon
- Use `deck run` in a terminal or set it up as a launch agent/systemd service
- Icons work best as square PNGs around 72x72 or 96x96 pixels

## Requirements

- macOS (uses system fonts and `open` command)
- Elgato Stream Deck device
- USB access permissions for HID devices
