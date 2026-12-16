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
    fs::write(&path, &text).with_context(|| path.display().to_string())?;
    Ok(text)
}

impl Repo {
    /// Has the spec name each of `entries`, beside what it names already; which it did not yet. It
    /// may use them before, and others it still lacks.
    ///
    /// # Errors
    ///
    /// When the spec does not read with them, names another of that name, or cannot be written.
    pub fn add(&mut self, entries: &[&Entry]) -> Result<Vec<bool>> {
        let (mut text, mut added) = (self.text.clone(), Vec::new());
        for entry in entries {
            let named = entry.named();
            let named =
                named.with_context(|| format!("`{}` is there without a line", entry.name))?;
            let more = named.within(&text)?;
            added.push(more.is_some());
            text = more.unwrap_or(text);
        }
        let spec = Spec::draft(&text)?;
        let languages = entries.iter().filter(|entry| entry.subject == Subject::Language);
        for entry in languages {
            for other in spec.languages.iter().filter(|other| other.path != entry.url) {
                let name = self.manifest(&other.path, &self.last()?)?.name;
                ensure!(name != entry.name, "arch.spec has `{name}` already: {}", other.path);
            }
        }
        self.write(Spec::FILE, &text)?;
        self.text = text;
        Ok(added)
    }

    /// Has its spec name `to` wherever it names `from`, for each such pair.
    ///
    /// # Errors
    ///
    /// When it does not read then, or cannot be written.
    pub fn replace(&mut self, pairs: &[(String, String)]) -> Result<()> {
        let quoted = |path: &str| format!("\"{path}\"");
        let text = pairs
            .iter()
            .fold(self.text.clone(), |text, (from, to)| text.replace(&quoted(from), &quoted(to)));
        Spec::draft(&text)?;
        self.write(Spec::FILE, &text)?;
        self.text = text;
        Ok(())
    }

    /// The rules its spec uses, and does not name.
    ///
    /// # Errors
    ///
    /// When it does not read.
    pub fn lacking(&self) -> Result<BTreeSet<String>> {
        let spec = Spec::draft(&self.text)?;
        Ok(spec.lacking().map(|check| check.config.name.clone()).collect())
    }

    /// The rules its spec names, and has no line of.
    ///
    /// # Errors
    ///
    /// When it does not read.
    pub fn idle(&self) -> Result<BTreeSet<String>> {
        let Spec { rules, checks, .. } = Spec::draft(&self.text)?;
        let idle = |name: &String| !checks.iter().any(|check| check.config.name == *name);
        Ok(rules.into_iter().map(|rule| rule.name).filter(idle).collect())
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
        if let Some(model) = &spec.model {
            let definition = self.described(&model.path, &lock)?;
            if definition.name == name {
                return Ok(Some(definition.about()));
            }
        }
        Ok(None)
    }
}
