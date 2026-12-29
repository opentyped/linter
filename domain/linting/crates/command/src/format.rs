use anyhow::Result;
use arch::Arch;

/// Writes the spec of `arch` in the one form it has, and locks it again: what it says is as it was. What it did.
///
/// # Errors
///
/// When the spec does not read, or cannot be written or locked.
pub(crate) fn format(arch: &Arch) -> Result<String> {
    // Never approve a spelling that the original spec would reject.
    arch.text().parse::<spec::Spec>().map_err(arch::invalid_spec)?;
    let text = spec::format(arch.text()).map_err(arch::invalid_spec)?;
    if text == arch.text() {
        return Ok("it is written so already".to_owned());
    }
    arch::relock(arch, &text)?;
    Ok("written in its form, and locked".to_owned())
}
