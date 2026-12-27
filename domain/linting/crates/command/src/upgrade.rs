use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

use anyhow::Result;
use arch::{Arch, catalog::Catalog};
use download::Cache;
use spec::{Module, Spec};

use crate::lock;

/// Has the spec of the repository `directory` is in name what it has of another release as it is in this one, and
/// locks it; what it did, a line each. A spec kept beside the code, as before 0.1.4, is moved into `arch/` first, and
/// only then must it be locked.
///
/// # Errors
///
/// When there is no release, the spec cannot be moved or read, it is not locked, or it cannot be locked again.
pub(crate) fn upgrade(directory: &Path, cache: &Cache) -> Result<String> {
    let moved = arch::upgrade(directory)?;
    let mut arch = Arch::open(directory, cache)?;
    arch.locked()?.map_err(arch::NoLock::failure)?;
    let catalog = Catalog::released()?;
    let (addresses, gone) = counterparts(&arch::finished(arch.text())?, &catalog);
    arch.replace(&addresses)?;
    lock::relock(&arch)?;
    let mut says = vec![format!("{} of {} now, and locked", addresses.len(), catalog.version)];
    says.extend(moved.then(|| "it is in arch/ now, with what is beside it".to_owned()));
    says.extend(gone);
    Ok(says.join("\n"))
}

/// Each address `spec` names of a release beside that of `catalog`, with its counterpart in that one; and, of each
/// that one has no more, that it stays.
fn counterparts(spec: &Spec, catalog: &Catalog) -> (BTreeMap<String, String>, BTreeSet<String>) {
    let (mut addresses, mut gone) = (BTreeMap::new(), BTreeSet::new());
    for url in spec.modules().map(Module::address) {
        let Some((to, file)) = counterpart(url, catalog) else { continue };
        if catalog.entries.iter().any(|entry| entry.url == to) {
            addresses.insert(url.to_owned(), to);
        } else {
            gone.insert(format!("{} has no {file}: {url} stays", catalog.version));
        }
    }
    (addresses, gone)
}

/// What `url`, `<releases>/<version>/<file>`, would be in the release of `catalog`, and its file; nothing when it is
/// of that release already, or of none that one is beside.
fn counterpart<'a>(url: &'a str, catalog: &Catalog) -> Option<(String, &'a str)> {
    let (of, file) = url.rsplit_once('/')?;
    let (releases, version) = of.rsplit_once('/')?;
    let release = format!("{releases}/{}/", catalog.version);
    let beside = catalog.entries.iter().any(|entry| entry.url.starts_with(&release));
    (version != catalog.version && beside).then(|| (release + file, file))
}
