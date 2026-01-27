use anyhow::Result;
use std::process::Command;

pub fn run_exec(cmd: &str) -> Result<()> {
    let expanded = shellexpand::tilde(cmd);

    Command::new("sh")
        .arg("-c")
        .arg(expanded.as_ref())
        .spawn()?;

    Ok(())
}
