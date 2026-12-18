//! What a spec is changed to by who does not write it by hand. It may still lack something.

use std::collections::BTreeSet;

use crate::entry::{Entry, Kind};
use anyhow::{Result, ensure};
use source::Modules;
use spec::{Added, Quoted};

use crate::kept::Kept;

/// A spec that is being changed.
pub struct Draft<'a> {
    pub(crate) kept: &'a mut Kept,
    pub(crate) modules: Modules,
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
            if let Added::Now(more) = spec::add(&text, entry.module())? {
                text = more;
                added.push(true);
            } else {
                added.push(false);
            }
        }
        let spec: spec::Draft = text.parse()?;
        let languages = entries.iter().filter(|entry| matches!(entry.kind, Kind::Language(_)));
        for entry in languages {
            let others = spec.languages().iter().map(|other| other.location().as_str());
            for other in others.filter(|other| *other != entry.url) {
                let name = self.modules.definition(other)?.name;
                ensure!(name != entry.name, "arch.spec has `{name}` already: {other}");
            }
        }
        self.kept.text = text;
        self.kept.keep()?;
        Ok(added)
    }

    /// Has its spec name `to` wherever it names `from`, for each such pair.
    ///
    /// # Errors
    ///
    /// When it does not read then, or cannot be written.
    pub fn replace(&mut self, pairs: &[(String, String)]) -> Result<()> {
        let quoted = |path: &str| Quoted(path).to_string();
        let text = pairs.iter().fold(self.kept.text.clone(), |text, (from, to)| {
            text.replace(&quoted(from), &quoted(to))
        });
        text.parse::<spec::Draft>()?;
        self.kept.text = text;
        self.kept.keep().map(drop)
    }

    /// The rules its spec uses, and does not name.
    ///
    /// # Errors
    ///
    /// When it does not read.
    pub fn lacking(&self) -> Result<BTreeSet<String>> {
        let draft: spec::Draft = self.kept.text.parse()?;
        Ok(draft.undeclared().map(|check| check.rule().to_string()).collect())
    }

    /// The rules its spec names, and has no line of.
    ///
    /// # Errors
    ///
    /// When it does not read.
    pub fn idle(&self) -> Result<BTreeSet<String>> {
        let draft: spec::Draft = self.kept.text.parse()?;
        let idle =
            |rule: &&spec::Rule| !draft.checks().iter().any(|check| check.rule() == rule.name());
        Ok(draft.rules().iter().filter(idle).map(|rule| rule.name().to_string()).collect())
    }
}
