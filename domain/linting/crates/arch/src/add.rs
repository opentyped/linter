use anyhow::{Result, ensure};
use spec::{Added, Draft, Lock};

use crate::{
    Arch,
    catalog::{Entry, Kind},
    definitions::definitions,
};

/// Has the spec of `arch` name each of `entries`, beside what it names already; whether each was not named yet.
/// It may use them before, and others it still lacks. All are named, or none.
///
/// # Errors
///
/// When the spec does not read with them, names another language of one's name, or cannot be written.
pub fn add(arch: &mut Arch, entries: &[&Entry]) -> Result<Vec<bool>> {
    let modules = arch.modules(arch.read::<Lock>()?.iter().flat_map(Lock::digests));
    let (mut text, mut added) = (arch.text().to_owned(), Vec::new());
    for entry in entries {
        let now = spec::add(&text, entry.module())?;
        added.push(matches!(now, Added::Now(_)));
        if let Added::Now(more) = now {
            text = more;
        }
    }
    let spec: Draft = text.parse()?;
    for entry in entries.iter().filter(|entry| matches!(entry.kind, Kind::Language(_))) {
        let others = spec.languages().iter().filter(|other| other.as_str() != entry.url);
        for found in definitions(others, &modules) {
            let (other, language) = found?;
            ensure!(language.name != entry.name, "arch.spec has `{}` already: {other}", entry.name);
        }
    }
    arch.rewrite(text)?;
    Ok(added)
}
