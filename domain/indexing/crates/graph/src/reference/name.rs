//! A name as it is written, in full: what an import is of, and what is named inside it.

use itertools::Itertools as _;
use lang::{Language, definition::ModuleSystem};

/// A name in full.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Name {
    /// All of it.
    pub text: String,
    /// How much of it is as an import writes it; after it are members.
    pub(crate) module_end: usize,
    /// Number of source selectors left after the last known declaration.
    pub(crate) suffix: usize,
}

impl Name {
    /// What is called `text`, as it is.
    #[must_use]
    pub fn new(text: &str) -> Self {
        Self { text: text.to_owned(), module_end: 0, suffix: 0 }
    }

    /// What an import names, all of it as the import writes it.
    #[must_use]
    pub(crate) fn imported(text: String) -> Self {
        Self { module_end: text.len(), text, suffix: 0 }
    }

    /// All that is in what it names, as an import of everything writes it: `std::fs::*`, where
    /// `member` is what marks a member.
    #[must_use]
    pub(crate) fn everything(self, member: &str) -> Self {
        Self { text: [&self.text, member, "*"].concat(), ..self }
    }

    /// What an import is of, without what it takes from there.
    #[must_use]
    pub fn module(&self) -> &str {
        &self.text[..self.module_end]
    }

    /// `path`, as an import has it, and `more` inside it.
    pub(crate) fn of(system: &ModuleSystem, path: &lang::unit::Name, more: &[String]) -> Self {
        let names = path.member.iter().chain(more);
        let text = names.fold(path.text.clone(), |text, name| text + system.member() + name);
        Self { text, module_end: path.text.len(), suffix: 0 }
    }

    /// In `task.handler()`, resolving only `task` establishes a use of the base.
    pub(crate) fn keep_prefix(&mut self, language: &Language, remaining: usize) {
        self.suffix = remaining;
        let cuts = self.cuts(Some(language));
        if let Some(end) = cuts.iter().rev().nth(remaining) {
            self.text.truncate(*end as usize);
            self.module_end = self.module_end.min(self.text.len());
        }
    }

    /// Where each of its parts ends in its text, as `language` joins them: what comes after is in it. `std`,
    /// `std::fs` and `std::fs::read`.
    #[must_use]
    pub fn cuts(&self, language: Option<&Language>) -> Vec<u32> {
        let Self { text, module_end, .. } = self;
        let Some(language) = language else { return vec![text.len() as u32] };
        let (system, (before, after)) = (&language.definition.modules, text.split_at(*module_end));
        let find = |text: &str, joint: &str, from: usize| -> Vec<usize> {
            text.match_indices(joint).map(|(at, _)| from + at).filter(|at| *at > 0).collect()
        };
        // Code may write all of a name: `\Symfony\Process::run`.
        let (separator, member, from) = (&system.separator, system.member(), before.len());
        let inside = [find(after, separator, from), find(after, member, from)].concat();
        let ends = find(before, separator, 0).into_iter().chain(inside).sorted_unstable().dedup();
        ends.chain([text.len()]).map(|end| end as u32).collect()
    }
}
