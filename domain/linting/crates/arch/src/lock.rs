use anyhow::Result;
use source::{digest, is_remote};
use spec::{DigestMap, Lock, Module, Spec};

use crate::Arch;

/// Locks the spec of `arch` as it is: each URL it names as `known` has it, and only the others as they answer now.
///
/// # Errors
///
/// When the spec does not read, a URL does not answer, or `arch.lock` cannot be written.
pub fn lock(arch: &Arch, known: &DigestMap) -> Result<()> {
    let spec: Spec = arch.text().parse()?;
    let mut digests = DigestMap::default();
    for url in spec.modules().map(Module::source).filter(|module| is_remote(module)) {
        let digest = match known.get(url) {
            Some(digest) => digest.clone(),
            None => arch.cache.download(url)?.parse()?,
        };
        digests.keep(url, digest);
    }
    arch.save(&Lock::new(digest(arch.text().as_bytes()).parse()?, digests))
}
