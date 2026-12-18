use anyhow::Result;
use spec::{File, Lock, Path};

use crate::{Arch, definitions::definitions};

/// The file at `path` of `arch`, from its root, as its layers see it: one with the directory of its name, when the
/// first language of its spec that reads it has it so. Its languages are as it was last locked.
///
/// # Errors
///
/// When the spec, the lock or a language does not read.
pub fn place(arch: &Arch, path: &str) -> Result<File> {
    let spec = arch.spec()?;
    let modules = arch.modules(arch.read::<Lock>()?.iter().flat_map(Lock::digests));
    for found in definitions(spec.languages(), &modules) {
        let (_, language) = found?;
        if language.reads(path) {
            let path = Path::from(path);
            return Ok(if language.joins() { File::Stem(path) } else { File::Plain(path) });
        }
    }
    Ok(File::Plain(Path::from(path)))
}
