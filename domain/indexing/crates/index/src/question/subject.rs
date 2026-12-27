use anyhow::{Result, ensure};
use error::Kind as FailureKind;
use graph::Kind;
use store::Declaration;

use crate::{
    Index,
    answer::{self, Callee, Caller, Detail, Impact, Users, impact::Dependent},
};

/// What a name stands for in an index: something declared there, a file or what is in one.
pub(crate) struct Subject<'a> {
    index: &'a Index,
    declaration: Declaration,
}

impl<'a> Subject<'a> {
    /// `declaration`, of `index`.
    pub(crate) const fn new(index: &'a Index, declaration: Declaration) -> Self {
        Self { index, declaration }
    }

    /// What is called `name` in `index`. A path is as written where who asks is, and what something is in as any
    /// language writes it: `two.py:One.run`, `One::run`.
    ///
    /// # Errors
    ///
    /// When nothing is called so, or several things are.
    pub(crate) fn named(index: &'a Index, name: &str) -> Result<Self> {
        let name = name.replace("::", ".");
        let (path, own) =
            name.rsplit_once(':').map_or((name.as_str(), None), |(path, own)| (path, Some(own)));
        // What is no path is a name.
        let full = crate::lookup::optional(index.root.existing(path))?;
        let name = match (full, own) {
            (Some(path), Some(own)) => format!("{path}:{own}"),
            (Some(path), None) => path,
            (None, _) => name,
        };
        Ok(Self::new(index, index.store.declarations().get_named(&name)?))
    }

    /// What it is.
    pub(crate) const fn declaration(&self) -> &Declaration {
        &self.declaration
    }

    /// What was noted on it, each as it is shown with it: `ada on save: rounds down`, or `ada: …` on a file. Of a
    /// file, also what was noted on what is in it.
    ///
    /// # Errors
    ///
    /// When the index cannot be read.
    pub(crate) fn notes(&self) -> Result<Vec<String>> {
        let one = &self.declaration;
        let all = self.index.store.notes().find_in_file(&one.path)?.into_iter();
        let of = all.filter(|note| one.kind == Kind::File || note.qualified == one.qualified);
        let line =
            |store::Note { qualified, author, text, .. }: store::Note| match qualified.as_str() {
                "" => format!("{author}: {text}"),
                _ => format!("{author} on {qualified}: {text}"),
            };
        Ok(of.map(line).collect())
    }

    /// What uses it: where that is certain, and what may, by its name alone.
    ///
    /// # Errors
    ///
    /// When the index cannot be read.
    pub(crate) fn callers(&self) -> Result<Users<Caller>> {
        let store = &self.index.store;
        let certain =
            store.references().find_of(&self.declaration)?.iter().map(Caller::from).collect();
        let maybe = store.mentions().find_of(&self.declaration)?.iter().map(Caller::from).collect();
        Ok(Users::new(certain, maybe))
    }

    /// What it uses, where that is known.
    ///
    /// # Errors
    ///
    /// When the index cannot be read.
    pub(crate) fn callees(&self) -> Result<Vec<Callee>> {
        let used = self.index.store.references().find_by(&self.declaration)?;
        Ok(used.iter().map(Callee::from).collect())
    }

    /// Its code, with the comments and attributes right above it, each line with its number; none of a file.
    ///
    /// # Errors
    ///
    /// When its file cannot be read.
    pub(crate) fn code(&self) -> Result<String> {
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
    pub(crate) fn like(&self, max: usize) -> Result<Vec<Declaration>> {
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

    /// All of it: what it is, what was noted on it, its code, what uses it and what it uses.
    ///
    /// # Errors
    ///
    /// When the index or its file cannot be read.
    pub(crate) fn detail(&self) -> Result<Detail> {
        Ok(Detail {
            declaration: answer::Declaration::from(&self.declaration),
            notes: self.notes()?,
            users: self.callers()?,
            uses: self.callees()?,
            code: self.code()?,
        })
    }

    /// How far a change of it goes: what uses it, what uses that, and so on, to `depth`.
    ///
    /// # Errors
    ///
    /// When the index cannot be read.
    pub(crate) fn impact(&self, depth: u32) -> Result<Impact> {
        let found = self.index.store.dependents().find_of(&self.declaration, depth)?;
        let dependents = found.iter().map(Dependent::from).collect();
        Ok(Impact { dependents, maybe: self.callers()?.into_maybe() })
    }

    /// Keeps what `author` says of it: in place of what they said of it before.
    ///
    /// # Errors
    ///
    /// When `text` says nothing, or the index cannot be written.
    pub(crate) fn note(&self, text: &str, author: &str) -> Result<()> {
        ensure!(
            !text.trim().is_empty(),
            FailureKind::InvalidArgument.message("there is nothing to note")
        );
        let Declaration { path, qualified, .. } = self.declaration.clone();
        let (author, text) = (author.to_owned(), text.to_owned());
        self.index.store.notes().add(&store::Note { path, qualified, author, text })
    }
}
