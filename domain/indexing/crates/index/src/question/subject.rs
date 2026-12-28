use anyhow::{Result, ensure};
use error::Kind as FailureKind;
use graph::Kind;
use position::Lines;
use source::{Excerpt, Revision};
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

    /// Show only annotations whose reviewed lines still match the file.
    pub(crate) fn annotations(&self) -> Result<Vec<String>> {
        let one = &self.declaration;
        current(self.index, &one.path, (one.kind != Kind::File).then_some(one.lines))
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

    /// All of it: what it is, its annotations, its code, what uses it and what it uses.
    ///
    /// # Errors
    ///
    /// When the index or its file cannot be read.
    pub(crate) fn detail(&self) -> Result<Detail> {
        let one = &self.declaration;
        // The review token must identify exactly the bytes the user saw, including line endings.
        let bytes = self.index.root.read(&one.path)?;
        let excerpt = (one.kind != Kind::File)
            .then(|| Excerpt::of(&String::from_utf8_lossy(&bytes), one.lines));
        let range = excerpt.as_ref().and_then(Excerpt::range);
        Ok(Detail {
            declaration: answer::Declaration::from(one),
            path: one.path.clone(),
            start_line: range.map(|lines| lines.first),
            end_line: range.map(|lines| lines.last),
            source_revision: Revision::of(&bytes),
            annotations: self.annotations()?,
            users: self.callers()?,
            uses: self.callees()?,
            code: excerpt.map_or_else(String::new, |code| format!("{code}\n")),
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
}

/// Current notes overlapping the displayed lines, or all current notes for a whole file.
pub(super) fn current(index: &Index, path: &str, lines: Option<Lines>) -> Result<Vec<String>> {
    let filters = store::annotations::AnnotationFilter {
        path: Some(path),
        stale: Some(false),
        ..Default::default()
    };
    let page = store::annotations::list(index.root(), &filters)?;
    Ok(page
        .annotations
        .into_iter()
        .map(|item| item.content)
        .filter(|a| {
            lines.is_none_or(|span| {
                a.range.start_line <= u32::from(span.last)
                    && a.range.end_line >= u32::from(span.first)
            })
        })
        .map(|a| format!("{} at {}–{}: {}", a.group, a.range.start_line, a.range.end_line, a.note))
        .collect())
}
