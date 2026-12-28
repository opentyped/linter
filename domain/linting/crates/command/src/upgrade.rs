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
/// locks it; what it did, a line each. A spec kept beside the code, as before 0.1.4, is moved into `stopslop/` first, and
/// only then must it be locked.
///
/// # Errors
///
/// When there is no release, the spec cannot be moved or read, it is not locked, or it cannot be locked again.
pub(crate) fn upgrade(directory: &Path, cache: &Cache) -> Result<String> {
    let moved = arch::upgrade(directory)?;
    if moved {
        return Ok("Moved the project to stopslop/. Run `stopslop upgrade` again to update release modules.".into());
    }
    let mut arch = Arch::open(directory, cache)?;
    arch.locked()?.map_err(arch::NoLock::failure)?;
    let catalog = Catalog::released()?;
    let (addresses, gone) = counterparts(&arch::finished(arch.text())?, &catalog);
    arch.replace(&addresses)?;
    lock::relock(&arch)?;
    let mut says = vec![format!("{} of {} now, and locked", addresses.len(), catalog.version)];
    says.extend(gone);
    Ok(says.join("\n"))
}

/// Each address `spec` names of a release beside that of `catalog`, with its counterpart in that one; and, of each
/// that one has no more, that it stays.
fn counterparts(spec: &Spec, catalog: &Catalog) -> (BTreeMap<String, String>, BTreeSet<String>) {
    let (mut addresses, mut gone) = (BTreeMap::new(), BTreeSet::new());
    for url in spec.modules().map(Module::address) {
        let entries = catalog.entries.iter().map(|entry| entry.url.as_str());
        match counterpart(url, &catalog.version, entries) {
            Some(Ok(to)) => {
                addresses.insert(url.to_owned(), to.to_owned());
            }
            Some(Err(file)) => {
                gone.insert(format!("{} has no {file}: {url} stays", catalog.version));
            }
            None => {}
        }
    }
    (addresses, gone)
}

const RELEASES: &str = "https://github.com/opentyped/stopslop/releases/download";
const PREVIOUS: &str = "https://github.com/opentyped/linter/releases/download";

/// An earlier release asset has either a catalog URL or a filename missing from this release.
/// Leave current assets and unrelated addresses alone.
fn counterpart<'a, 'b>(
    url: &'a str,
    version: &str,
    entries: impl Iterator<Item = &'b str>,
) -> Option<Result<&'b str, &'a str>> {
    let (of, file) = url.rsplit_once('/')?;
    let (releases, tag) = of.rsplit_once('/')?;
    if tag.is_empty() || file.is_empty() || !releases.starts_with("https://") {
        return None;
    }
    let prefix = match Path::new(file).extension()?.to_str()? {
        "wasm" => "rule-",
        "toml" => "language-",
        _ => return None,
    };
    let mut candidate = None;
    for entry in entries {
        let Some((directory, asset)) = entry.rsplit_once('/') else { continue };
        let Some((root, current)) = directory.rsplit_once('/') else { continue };
        if current != version || !(root == releases || (root == RELEASES && releases == PREVIOUS)) {
            continue;
        }
        if entry == url {
            return None;
        }
        if asset == file {
            return Some(Ok(entry));
        }
        if asset.strip_prefix(prefix) == Some(file) {
            candidate = Some(Ok(entry));
        } else if tag != version && candidate.is_none() {
            candidate = Some(Err(file));
        }
    }
    candidate
}

#[cfg(test)]
mod tests {
    use super::{PREVIOUS, RELEASES, counterpart};

    #[test]
    fn old_and_prefixed_assets_follow_the_catalog() {
        let rule = format!("{RELEASES}/v2/rule-uses.wasm");
        let language = format!("{RELEASES}/v2/language-rust.toml");
        let entries = [rule.as_str(), language.as_str()];
        for root in [PREVIOUS, RELEASES] {
            for (file, expected) in [
                ("uses.wasm", rule.as_str()),
                ("rule-uses.wasm", rule.as_str()),
                ("rust.toml", language.as_str()),
                ("language-rust.toml", language.as_str()),
            ] {
                let old = format!("{root}/v1/{file}");
                assert_eq!(counterpart(&old, "v2", entries.into_iter()), Some(Ok(expected)));
            }
        }
        for url in entries {
            assert_eq!(counterpart(url, "v2", entries.into_iter()), None);
        }
        let plain = format!("{RELEASES}/v2/uses.wasm");
        let both = [rule.as_str(), plain.as_str()];
        assert_eq!(counterpart(&plain, "v2", both.into_iter()), None);
        let old = format!("{RELEASES}/v1/uses.wasm");
        assert_eq!(counterpart(&old, "v2", both.into_iter()), Some(Ok(plain.as_str())));
        let removed = format!("{PREVIOUS}/v1/gone.wasm");
        assert_eq!(counterpart(&removed, "v2", entries.into_iter()), Some(Err("gone.wasm")));
    }

    #[test]
    fn the_previous_repository_is_only_an_alias_for_the_official_release() {
        let old = format!("{PREVIOUS}/v1/uses.wasm");
        let other = "https://github.com/another/stopslop/releases/download/v2/rule-uses.wasm";
        assert_eq!(counterpart(&old, "v2", [other].into_iter()), None);
        let current = format!("{RELEASES}/v2/rule-uses.wasm");
        for url in ["./v1/uses.wasm", "/tmp/uses.wasm", "https://example.org/v1/uses.wasm", other] {
            assert_eq!(counterpart(url, "v2", [current.as_str()].into_iter()), None);
        }
    }
}
