//! A name as it is written, in full: what an import is of, and what is named inside it.

mod id;
mod role;

use lang::{Imports, Language, Path};

pub(crate) use id::Id;
pub(crate) use role::Role;

/// A name in full.
#[derive(Clone, Debug)]
pub struct Name {
    /// All of it.
    pub text: String,
    /// How much of it is as an import writes it; after it are members.
    pub(crate) path: usize,
}

impl Name {
    /// What is called `text`, as it is.
    #[must_use]
    pub fn new(text: &str) -> Self {
        Self { text: text.to_owned(), path: 0 }
    }

    /// What an import names, all of it as the import writes it.
    #[must_use]
    pub(crate) fn imported(text: String) -> Self {
        Self { path: text.len(), text }
    }

    /// What an import is of, without what it takes from there.
    #[must_use]
    pub fn whole(&self) -> &str {
        &self.text[..self.path]
    }

    /// `path`, as an import has it, and `more` inside it.
    pub(crate) fn of(imports: &Imports, path: &Path, more: &[String]) -> Self {
        let names = path.member.iter().chain(more);
        let text = names.fold(path.text.clone(), |text, name| text + imports.member() + name);
        Self { text, path: path.text.len() }
    }

    /// Where each of its parts ends in its text, as `language` joins them: what comes after is in it. `std`,
    /// `std::fs` and `std::fs::read`.
    #[must_use]
    pub fn cuts(&self, language: Option<&Language>) -> Vec<u32> {
        let Self { text, path } = self;
        let mut ends = Vec::new();
        if let Some(language) = language {
            let imports = &language.imports();
            let (before, after) = text.split_at(*path);
            let find = |text: &str, joint: &str, from: usize| -> Vec<usize> {
                text.match_indices(joint).map(|(at, _)| from + at).filter(|at| *at > 0).collect()
            };
            ends = find(before, &imports.separator, 0);
            // Code may write all of a name: `\Symfony\Process::run`.
            ends.extend(find(after, &imports.separator, before.len()));
            ends.extend(find(after, imports.member(), before.len()));
            ends.sort_unstable();
            ends.dedup();
        }
        ends.push(text.len());
        ends.into_iter().map(|end| end as u32).collect()
    }
}

/// Whether `letter` may be in a name.
pub(crate) fn is_letter(letter: char) -> bool {
    letter.is_alphanumeric() || letter == '_'
}
