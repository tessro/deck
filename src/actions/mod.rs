mod exec;
mod hotkey;
mod open;

pub use exec::*;
pub use hotkey::*;
pub use open::*;

use crate::config::Action;
use anyhow::Result;

pub fn execute_action(action: &Action) -> Result<()> {
    match action {
        Action::Exec(cmd) => run_exec(cmd),
        Action::Hotkey(keys) => run_hotkey(keys),
        Action::Open(target) => run_open(target),
    }
}

pub fn execute_actions(actions: &[Action]) -> Result<()> {
    for action in actions {
        execute_action(action)?;
    }
    Ok(())
}
