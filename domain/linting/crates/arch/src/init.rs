//! A spec to begin with, and its lock.

use std::path::Path;

use anyhow::{Context as _, Result, ensure};
use source::{Cache, Files, Folder};
use spec::Spec;

use crate::{
    Arch,
    arch::write,
    catalog::Catalog,
    entry::{Entry, Kind},
    lock::lock,
};

/// What holds in any repository, whatever its layers are: a rule, and the line that checks it.
const RULES: [(&str, &str); 2] = [("cycles", "cycles \"files\""), ("versions", "versions")];

/// What a person does next, written below what holds already.
const NEXT: &str = "\
// Layers come next, after `linter add uses`: the most generic first, and each says what it may use.
//
//     layer \"packages\" \"packages/*\" { uses }
//     layer \"apps\" \"apps/*\" { uses \"packages\" }
//
// `linter catalog` lists what else can be held, and `linter add <name>` takes it in. `linter lock` after a change.
//
// What is wrong today need not be mended first: once the layers are there, `linter accept` keeps it as known, and
// checks tell what is new from then on. That is for a person to decide.
";

/// Writes a spec to begin with in `directory`, in the languages of its files, from `catalog`, and locks it: the
/// modules of the release as it was built with them, the others as they answer. Nothing is written when one of them
/// does not, not even `arch/`.
///
/// # Errors
///
/// When there is one, no file is in a language of `catalog`, or what it names cannot be had.
pub fn init(directory: &Path, catalog: &Catalog, cache: &Cache) -> Result<Arch> {
    let directory = directory.canonicalize().with_context(|| directory.display().to_string())?;
    ensure!(!directory.join(Spec::FILE).exists(), "there is an {} already", Spec::FILE);
    let Files { all, .. } = Files::of(&directory)?;
    let spoken = |entry: &&Entry| match &entry.kind {
        Kind::Language(definition) => all.iter().any(|file| definition.reads(file)),
        Kind::Rule { .. } => false,
    };
    let languages = catalog.entries.iter().filter(spoken);
    let languages: Vec<String> = languages.map(|entry| entry.module().to_string()).collect();
    ensure!(!languages.is_empty(), "no file here is in a language of {}", catalog.version);
    let rule = |(name, _): &(&str, &str)| {
        let entry = catalog.get(name).with_context(|| format!("there is no `{name}`"));
        entry.map(|entry| entry.module().to_string())
    };
    let rules = RULES.iter().map(rule).collect::<Result<Vec<_>>>()?;
    let checks = RULES.map(|(_, check)| check).join("\n");
    let (languages, rules) = (languages.join("\n"), rules.join("\n"));
    let text = format!("{languages}\n\n{rules}\n\n{checks}\n\n{NEXT}");
    let folder = Folder { root: directory.clone(), directory };
    let arch = Arch { folder, text, cache: cache.clone() };
    lock(&arch, &catalog.digests())?;
    write(&arch.folder.root, Spec::FILE, &arch.text)?;
    Ok(arch)
}
