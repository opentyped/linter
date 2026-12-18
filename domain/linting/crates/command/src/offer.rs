//! What a release offers a spec: its rules and languages, and what each says of itself.

use std::{collections::BTreeSet, path::Path};

use anyhow::Result;
use arch::Arch;
use arch::Catalog;
use source::Cache;

use crate::lock;

/// Has the spec of `arch` name what it has of another release as it is in this one, and locks it.
/// Says what it did.
pub(crate) fn upgrade(directory: &Path, cache: &Cache) -> Result<String> {
    let moved = arch::upgrade(directory)?;
    let mut arch = Arch::open(directory, cache)?;
    arch.locked()?;
    let Catalog { version, entries } = Catalog::released()?;
    let spec = arch.spec()?;
    let (mut pairs, mut gone) = (BTreeSet::new(), BTreeSet::new());
    for url in spec.modules().map(spec::Module::location) {
        // `<releases>/<version>/<file>`.
        let Some((of, file)) = url.rsplit_once('/') else { continue };
        let Some((releases, other)) = of.rsplit_once('/') else { continue };
        let here = format!("{releases}/{version}/");
        if other == version || !entries.iter().any(|entry| entry.url.starts_with(&here)) {
            continue;
        }
        let to = here + file;
        if entries.iter().any(|entry| entry.url == to) {
            pairs.insert((url.to_owned(), to));
        } else {
            gone.insert(format!("{version} has no {file}: {url} stays"));
        }
    }
    arch::readdress(&mut arch, &pairs.iter().cloned().collect::<Vec<_>>())?;
    lock::relock(&arch)?;
    let mut says = vec![format!("{} of {version} now, and locked", pairs.len())];
    says.extend(moved.then(|| "it is in arch/ now, with what is beside it".to_owned()));
    says.extend(gone);
    Ok(says.join("\n"))
}

/// Writes a spec to begin with in `directory`, and locks it; its text.
pub(crate) fn init(directory: &Path, cache: &Cache) -> Result<String> {
    let arch = arch::init(directory, &Catalog::released()?, cache)?;
    Ok(arch.text().to_owned())
}

/// Writes the spec of `arch` in the one form it has, and locks it again: what it says is as it was.
pub(crate) fn format(arch: &mut Arch) -> Result<String> {
    if !arch.rewrite(spec::format(arch.text())?)? {
        return Ok("it is written so already".to_owned());
    }
    lock::relock(arch)?;
    Ok("written in its form, and locked".to_owned())
}
