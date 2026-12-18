use anyhow::Result;
use spec::{Draft, Quoted};

use crate::Arch;

/// Has the spec of `arch` name `to` wherever it names `from`, for each such pair: what is looked for is written as
/// the spec writes it.
///
/// # Errors
///
/// When it does not read then, or cannot be written.
pub fn readdress(arch: &mut Arch, pairs: &[(String, String)]) -> Result<()> {
    let quoted = |text: &str| Quoted(text).to_string();
    let text = pairs.iter().fold(arch.kept.text().to_owned(), |text, (from, to)| {
        text.replace(&quoted(from), &quoted(to))
    });
    text.parse::<Draft>()?;
    arch.kept.rewrite(text).map(drop)
}
