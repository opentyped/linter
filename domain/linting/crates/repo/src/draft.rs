//! What a spec is changed to by who does not write it by hand. It may still lack something.

use std::collections::BTreeSet;

use anyhow::{Context as _, Result, ensure};
use catalog::{Entry, Subject};
use spec::Spec;

use crate::{kept::Kept, modules::Modules};

/// A spec that is being changed.
pub struct Draft<'a> {
    pub(crate) kept: &'a mut Kept,
    pub(crate) modules: &'a Modules,
}

impl Draft<'_> {
    /// Has the spec name each of `entries`, beside what it names already; which it did not yet. It
    /// may use them before, and others it still lacks.
    ///
    /// # Errors
    ///
    /// When the spec does not read with them, names another of that name, or cannot be written.
    pub fn add(&mut self, entries: &[&Entry]) -> Result<Vec<bool>> {
        let (mut text, mut added) = (self.kept.text.clone(), Vec::new());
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
                let name = self.modules.manifest(&other.path, &self.kept.last()?)?.name;
                ensure!(name != entry.name, "arch.spec has `{name}` already: {}", other.path);
            }
        }
        self.kept.write(Spec::FILE, &text)?;
        self.kept.text = text;
        Ok(added)
    }

    /// Has its spec name `to` wherever it names `from`, for each such pair.
    ///
    /// # Errors
    ///
    /// When it does not read then, or cannot be written.
    pub fn replace(&mut self, pairs: &[(String, String)]) -> Result<()> {
        let quoted = |path: &str| format!("\"{path}\"");
        let text = pairs.iter().fold(self.kept.text.clone(), |text, (from, to)| {
            text.replace(&quoted(from), &quoted(to))
        });
        Spec::draft(&text)?;
        self.kept.write(Spec::FILE, &text)?;
        self.kept.text = text;
        Ok(())
    }

    /// The rules its spec uses, and does not name.
    ///
    /// # Errors
    ///
    /// When it does not read.
    pub fn lacking(&self) -> Result<BTreeSet<String>> {
        let spec = Spec::draft(&self.kept.text)?;
        Ok(spec.lacking().map(|check| check.config.name.clone()).collect())
    }

    /// The rules its spec names, and has no line of.
    ///
    /// # Errors
    ///
    /// When it does not read.
    pub fn idle(&self) -> Result<BTreeSet<String>> {
        let Spec { rules, checks, .. } = Spec::draft(&self.kept.text)?;
        let idle = |name: &String| !checks.iter().any(|check| check.config.name == *name);
        Ok(rules.into_iter().map(|rule| rule.name).filter(idle).collect())
    }
}
