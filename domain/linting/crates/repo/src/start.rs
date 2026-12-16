//! A spec to begin with.

use std::{collections::BTreeSet, fs, path::Path};

use anyhow::{Context as _, Result, ensure};
use catalog::{Catalog, Entry, Subject};
use spec::Spec;

use crate::files::Files;

/// What holds in any repository, whatever its layers are: a rule, and the line that checks it.
const FIRST: [(&str, &str); 2] = [("cycles", "cycles \"files\""), ("versions", "versions")];

const LAYERS: &str = "\
// Layers come next, the most generic first. Each says what it may use:
//
//     layer \"packages\" \"packages/*\" { uses }
//     layer \"apps\" \"apps/*\" { uses \"packages\" }
//
// `linter catalog` lists what else can be held, and `linter add <name>` takes it in.
";

/// Writes an `arch.spec` in `directory` for the languages of its files, from `catalog`; its text.
///
/// # Errors
///
/// When there is one, or no file is in a language of `catalog`.
pub fn start(directory: &Path, catalog: &Catalog) -> Result<String> {
    let directory = directory.canonicalize().with_context(|| directory.display().to_string())?;
    let path = directory.join(Spec::FILE);
    ensure!(!path.exists(), "there is an {} already", Spec::FILE);
    let Files { all, .. } = Files::of(&directory)?;
    let ends = all.iter().filter_map(|file| Some(file.rsplit_once('.')?.1));
    let ends: BTreeSet<&str> = ends.collect();
    let spoken = |entry: &&Entry| {
        let mut own = entry.extensions.iter();
        entry.subject == Subject::Language && own.any(|end| ends.contains(end.as_str()))
    };
    let languages = catalog.entries.iter().filter(spoken);
    let languages: Vec<String> =
        languages.filter_map(|entry| Some(entry.named()?.to_string())).collect();
    ensure!(!languages.is_empty(), "no file here is in a language of {}", catalog.version);
    let rule = |(name, _): &(&str, &str)| {
        let entry = catalog.find(name).with_context(|| format!("there is no `{name}`"));
        entry.map(|entry| entry.named().map(|named| named.to_string()).unwrap_or_default())
    };
    let rules = FIRST.iter().map(rule).collect::<Result<Vec<_>>>()?;
    let checks = FIRST.map(|(_, check)| check).join("\n");
    let (languages, rules) = (languages.join("\n"), rules.join("\n"));
    let text = format!("{languages}\n\n{rules}\n\n{checks}\n\n{LAYERS}");
    path.parent().map_or(Ok(()), fs::create_dir_all)?;
    fs::write(&path, &text).with_context(|| path.display().to_string())?;
    Ok(text)
}
