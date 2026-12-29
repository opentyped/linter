use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

use anyhow::Result;
use arch::{Arch, catalog::Catalog};
use download::Cache;
use spec::{Module, Spec};

/// Migrate legacy project files first. On an existing project, update matching release URLs and pins.
pub(crate) fn upgrade(directory: &Path, cache: &Cache) -> Result<String> {
    let moved = arch::upgrade(directory)?;
    if moved {
        return Ok("Moved the project to stopslop/. Review stopslop.spec and run `stopslop lock` if needed. Then run `stopslop upgrade` to update release modules.".into());
    }
    let arch = Arch::open(directory, cache)?;
    arch.locked()?.map_err(arch::NoLock::failure)?;
    let catalog = Catalog::released()?;
    let (addresses, gone) = counterparts(&arch::finished(arch.text())?, &catalog);
    let (text, changed) = spec::replace(arch.text(), &addresses).map_err(arch::invalid_spec)?;
    arch::relock(&arch, &text)?;
    let mut says = vec![format!("{changed} of {} now, and locked", catalog.version)];
    says.extend(gone);
    Ok(says.join("\n"))
}

/// Report retired assets separately so the user knows which pins remain on an older release.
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

struct Asset<'a> {
    root: &'a str,
    tag: &'a str,
    file: &'a str,
}

impl<'a> Asset<'a> {
    fn parse(url: &'a str) -> Option<Self> {
        let (directory, file) = url.rsplit_once('/')?;
        let (root, tag) = directory.rsplit_once('/')?;
        if !root.starts_with("https://") || tag.is_empty() || file.is_empty() {
            return None;
        }
        Some(Self { root, tag, file })
    }

    fn belongs_to(&self, root: &str, version: &str) -> bool {
        self.tag == version && (self.root == root || (self.root == RELEASES && root == PREVIOUS))
    }
}

/// Prefer an exact filename, then try the prefix introduced when rule and language assets were split.
fn counterpart<'a, 'b>(
    url: &'a str,
    version: &str,
    entries: impl Iterator<Item = &'b str>,
) -> Option<Result<&'b str, &'a str>> {
    let source = Asset::parse(url)?;
    let prefix = match Path::new(source.file).extension()?.to_str()? {
        "wasm" => "rule-",
        "toml" => "language-",
        _ => return None,
    };
    let mut candidate = None;
    for entry in entries {
        let Some(asset) = Asset::parse(entry) else { continue };
        if !asset.belongs_to(source.root, version) {
            continue;
        }
        if asset.file == source.file {
            return (entry != url).then_some(Ok(entry));
        }
        if asset.file.strip_prefix(prefix) == Some(source.file) {
            candidate = Some(Ok(entry));
        } else if source.tag != version && candidate.is_none() {
            candidate = Some(Err(source.file));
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
