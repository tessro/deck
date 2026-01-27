use anyhow::Result;

pub fn run_open(target: &str) -> Result<()> {
    let expanded = shellexpand::tilde(target);
    open::that(expanded.as_ref())?;
    Ok(())
}
