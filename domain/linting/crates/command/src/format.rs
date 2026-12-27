use anyhow::Result;
use arch::Arch;

use crate::lock;

/// Writes the spec of `arch` in the one form it has, and locks it again: what it says is as it was. What it did.
///
/// # Errors
///
/// When the spec does not read, or cannot be written or locked.
pub(crate) fn format(arch: &mut Arch) -> Result<String> {
    if !arch.rewrite(spec::format(arch.text()).map_err(arch::invalid_spec)?)? {
        return Ok("it is written so already".to_owned());
    }
    lock::relock(arch)?;
    Ok("written in its form, and locked".to_owned())
}
