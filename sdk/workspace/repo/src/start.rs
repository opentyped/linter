//! A spec to begin with, and what is added to one.

use std::{collections::BTreeSet, fs, path::Path};

use anyhow::{Context as _, Result, ensure};
use catalog::{Catalog, Entry, Subject};
use spec::Spec;

use crate::{Repo, files::Files};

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
    let languages: Vec<String> = catalog.entries.iter().filter(spoken).map(Entry::line).collect();
    ensure!(!languages.is_empty(), "no file here is in a language of {}", catalog.version);
    let rule = |(name, _): &(&str, &str)| {
        let entry = catalog.find(name).with_context(|| format!("there is no `{name}`"));
        entry.map(Entry::line)
    };
    let rules = FIRST.iter().map(rule).collect::<Result<Vec<_>>>()?;
    let checks = FIRST.map(|(_, check)| check).join("\n");
    let (languages, rules) = (languages.join("\n"), rules.join("\n"));
    let text = format!("{languages}\n\n{rules}\n\n{checks}\n\n{LAYERS}");
    fs::write(&path, &text).with_context(|| path.display().to_string())?;
    Ok(text)
}

impl Repo {
    /// Has the spec name each of `entries`, beside what it names already; which it did not yet. It
    /// may use them before: then this is what it lacks.
    ///
    /// # Errors
    ///
    /// When the spec does not read with them, names another by that name, or cannot be written.
    pub fn add(&mut self, entries: &[&Entry]) -> Result<Vec<bool>> {
        let mut text: Vec<String> = self.text.lines().map(str::to_owned).collect();
        let mut added = Vec::new();
        for entry in entries {
            let (line, word) = (entry.line(), entry.word());
            let names = |text: &str| text.contains(&format!("\"{}\"", entry.url));
            added.push(!text.iter().any(|text| names(text)));
            if added.last() == Some(&false) {
                continue;
            }
            // A rule may have more lines, of what it may run: it ends where that does.
            let last = text.iter().rposition(|text| text.starts_with(word));
            let mut at = last.map_or(0, |last| last + 1);
            while at > 0 && at < text.len() && open(&text[..at]) {
                at += 1;
            }
            text.insert(at, line);
        }
        let text = text.join("\n") + "\n";
        Spec::parse(&text)?;
        self.write(Spec::FILE, &text)?;
        self.text = text;
        Ok(added)
    }

    /// What the rule or language that its spec calls `name` says of itself; nothing when it has
    /// none.
    ///
    /// # Errors
    ///
    /// When that cannot be read.
    pub fn about(&self, name: &str) -> Result<Option<String>> {
        let (spec, lock) = (self.spec()?, self.last()?);
        if let Some(rule) = spec.rules.iter().find(|rule| rule.name == name) {
            let wasm = self.module(&rule.module, &lock)?;
            return host::about(&host::engine()?, &wasm).map(Some);
        }
        for language in &spec.languages {
            let definition = self.manifest(&language.path, &lock)?;
            if definition.name == name {
                return Ok(Some(definition.about()));
            }
        }
        Ok(None)
    }
}

/// Whether a brace of the last of `lines` is not closed in it.
fn open(lines: &[String]) -> bool {
    let count = |brace: char| lines.join("\n").matches(brace).count();
    count('{') > count('}')
}
