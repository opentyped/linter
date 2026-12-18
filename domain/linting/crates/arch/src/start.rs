//! A spec to begin with.

use std::{collections::BTreeSet, path::Path};

use anyhow::{Context as _, Result, ensure};
use source::{Cache, Files, Folder};
use spec::Spec;

use crate::{
    Arch,
    catalog::{Catalog, Entry, Subject},
    kept::Kept,
};

/// What holds in any repository, whatever its layers are: a rule, and the line that checks it.
const FIRST: [(&str, &str); 2] = [("cycles", "cycles \"files\""), ("versions", "versions")];

const LAYERS: &str = "\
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

/// One to begin with for `directory`, in the languages of its files, from `catalog`. Nothing is written yet: what
/// it names may not be had.
///
/// # Errors
///
/// When there is one, or no file is in a language of `catalog`.
pub fn start(directory: &Path, catalog: &Catalog, cache: &Cache) -> Result<Arch> {
    let directory = directory.canonicalize().with_context(|| directory.display().to_string())?;
    ensure!(!directory.join(Spec::FILE).exists(), "there is an {} already", Spec::FILE);
    let Files { all, .. } = Files::of(&directory)?;
    let ends = all.iter().filter_map(|file| Some(file.rsplit_once('.')?.1));
    let ends: BTreeSet<&str> = ends.collect();
    let spoken = |entry: &&Entry| {
        let mut own = entry.extensions.iter();
        entry.subject == Subject::Language && own.any(|end| ends.contains(end.as_str()))
    };
    let languages = catalog.entries.iter().filter(spoken);
    let languages: Vec<String> = languages.map(|entry| entry.module().to_string()).collect();
    ensure!(!languages.is_empty(), "no file here is in a language of {}", catalog.version);
    let rule = |(name, _): &(&str, &str)| {
        let entry = catalog.find(name).with_context(|| format!("there is no `{name}`"));
        entry.map(|entry| entry.module().to_string())
    };
    let rules = FIRST.iter().map(rule).collect::<Result<Vec<_>>>()?;
    let checks = FIRST.map(|(_, check)| check).join("\n");
    let (languages, rules) = (languages.join("\n"), rules.join("\n"));
    let text = format!("{languages}\n\n{rules}\n\n{checks}\n\n{LAYERS}");
    let kept = Kept { root: directory.clone(), text };
    let folder = Folder { root: directory.clone(), directory };
    Ok(Arch { folder, kept, cache: cache.clone() })
}
