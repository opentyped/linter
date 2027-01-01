use anyhow::{Result, ensure};
use error::{Kind as FailureKind, ResultExt as _};
use graph::Kind;
use store::Declaration;

use super::{Callee, Caller, Consumers, Impact, impact::Dependent};
use crate::Index;

/// A declaration resolved in a specific index snapshot.
pub(super) struct Subject<'a> {
    index: &'a Index,
    declaration: Declaration,
}

impl<'a> Subject<'a> {
    /// `declaration`, of `index`.
    pub(super) const fn new(index: &'a Index, declaration: Declaration) -> Self {
        Self { index, declaration }
    }

    /// What is called `name` in `index`. A path is as written where who asks is, and what something is in as any
    /// language writes it: `two.py:One.run`, `One::run`.
    ///
    /// # Errors
    ///
    /// When nothing is called so, or several things are.
    pub(super) fn named(index: &'a Index, name: &str) -> Result<Self> {
        let name = name.replace("::", ".");
        let (path, own) =
            name.rsplit_once(':').map_or((name.as_str(), None), |(path, own)| (path, Some(own)));
        // What is no path is a name.
        let full = index.root.existing(path).optional()?;
        let name = match (full, own) {
            (Some(path), Some(own)) => format!("{path}:{own}"),
            (Some(path), None) => path,
            (None, _) => name,
        };
        Ok(Self::new(index, index.store.declarations().get_named(&name)?))
    }

    /// What it is.
    pub(super) const fn declaration(&self) -> &Declaration {
        &self.declaration
    }

    /// Confirmed uses and possible callers of this declaration.
    ///
    /// # Errors
    ///
    /// When the index cannot be read.
    pub(super) fn callers(&self) -> Result<Consumers<Caller>> {
        let confirmed = self.index.store.references().find_of(&self.declaration)?;
        self.callers_with_mentions(confirmed)
    }

    /// Look up possible callers by name and exclude sites already confirmed for this declaration.
    pub(super) fn callers_with_mentions(
        &self,
        confirmed: Vec<store::Reference>,
    ) -> Result<Consumers<Caller>> {
        let certain = confirmed.into_iter().map(|row| Caller::from(&row)).collect();
        let mentions = self.index.store.mentions();
        let maybe = mentions.find_of(&self.declaration)?.iter().map(Caller::from).collect();
        Ok(Consumers::new(certain, maybe))
    }

    /// What it uses, where that is known.
    ///
    /// # Errors
    ///
    /// When the index cannot be read.
    pub(super) fn callees(&self) -> Result<Vec<Callee>> {
        let used = self.index.store.references().find_by(&self.declaration)?;
        Ok(used.iter().map(Callee::from).collect())
    }

    /// Its code, with the comments and attributes right above it, each line with its number; none of a file.
    ///
    /// # Errors
    ///
    /// When its file cannot be read.
    pub(super) fn code(&self) -> Result<String> {
        let one = &self.declaration;
        if one.kind == Kind::File {
            return Ok(String::new());
        }
        Ok(format!("{}\n", self.index.root.lines(&one.path, one.lines)?))
    }

    /// The `max` things that are most like it, by what is written in them: of its kind, where a function and a
    /// method are one, and neither it, nor what holds it or is in it.
    ///
    /// # Errors
    ///
    /// When there is none, or the index cannot be read.
    pub(super) fn like(&self, max: usize) -> Result<Vec<Declaration>> {
        let one = &self.declaration;
        let text = self.index.root.lines(&one.path, one.body)?.text();
        // All that is about it, so that no guess of how many are of another kind leaves out what is like it.
        let found = self.index.about(&text, usize::MAX)?.into_iter();
        let found = found.filter(|other| {
            let same = other.kind == one.kind || one.kind.is_callable() && other.kind.is_callable();
            same && other.id != one.id && !one.holds(other) && !other.holds(one)
        });
        let found: Vec<Declaration> = found.take(max).collect();
        ensure!(
            !found.is_empty(),
            FailureKind::NotFound.message(format!("nothing else here is like `{}`", one.name))
        );
        Ok(found)
    }

    /// How far a change of it goes: what uses it, what uses that, and so on, to `depth`.
    ///
    /// # Errors
    ///
    /// When the index cannot be read.
    pub(super) fn impact(&self, depth: u32) -> Result<Impact> {
        let found = self.index.store.dependents().find_of(&self.declaration, depth)?;
        let dependents = found.iter().map(Dependent::from).collect();
        Ok(Impact { dependents, maybe: self.callers()?.into_maybe() })
    }
}
