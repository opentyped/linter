use std::collections::{BTreeMap, BTreeSet};

use crate::Index;
use anyhow::{Result, ensure};
use graph::Kind;
use store::{Declaration, Note};

use crate::found::{Around, Noted, Use};

/// Who looks things up in an index.
#[derive(Clone, Copy)]
pub(crate) struct Reader<'a>(pub(crate) &'a Index);

impl Reader<'_> {
    /// The `max` things that `question` is most about.
    pub(crate) fn about(self, question: &str, max: u32) -> Result<Vec<Declaration>> {
        let found = self.0.about(question, max as usize)?;
        ensure!(!found.is_empty(), "nothing here is about that: ask in other words");
        Ok(found)
    }

    /// What is called `name`. A path is as written where who asks is, and what something is in as any language does.
    pub(crate) fn one(self, name: &str) -> Result<Declaration> {
        let name = name.replace("::", ".");
        let (path, own) =
            name.rsplit_once(':').map_or((name.as_str(), None), |(path, own)| (path, Some(own)));
        let full = self.0.folder.existing(path).ok();
        let name = match (full, own) {
            (Some(path), Some(own)) => format!("{path}:{own}"),
            (Some(path), None) => path,
            (None, _) => name,
        };
        self.0.store.declarations().get_named(&name)
    }

    /// The `max` things that are most like `one`, by what is written in them: of its kind, where a function
    /// and a method are one.
    pub(crate) fn like(self, one: &Declaration, max: usize) -> Result<Vec<Declaration>> {
        let callable = |one: &Declaration| [Kind::Function, Kind::Method].contains(&one.kind);
        let text = self.0.folder.lines(&one.path, one.lines.into())?;
        let found = self.0.about(&text, max.saturating_mul(4))?.into_iter();
        let found = found.filter(|other| {
            let same = other.kind == one.kind || callable(one) && callable(other);
            same && other.id != one.id && !one.holds(other) && !other.holds(one)
        });
        let found: Vec<Declaration> = found.take(max).collect();
        ensure!(!found.is_empty(), "nothing else here is like `{}`", one.name);
        Ok(found)
    }

    /// What uses `one`.
    pub(crate) fn users(self, one: &Declaration) -> Result<Around> {
        let sure: Vec<Use> = self.0.store.usages().find_of(one)?.iter().map(Use::by).collect();
        let maybe = self.0.store.mentions().find_of(one)?;
        let maybe = maybe.iter().map(|it| Use::of(&it.by, it.line));
        Ok(Around { maybe: maybe.filter(|it| !sure.contains(it)).collect(), sure })
    }

    /// What `one` uses, where that is known.
    pub(crate) fn uses(self, one: &Declaration) -> Result<Vec<Use>> {
        Ok(self.0.store.usages().find_by(one)?.iter().filter_map(Use::to).collect())
    }

    /// What was noted on `one`: of a file, also on what is in it.
    pub(crate) fn notes(self, one: &Declaration) -> Result<Vec<String>> {
        let all = self.0.store.notes().find_of(&one.path)?;
        let of =
            all.iter().filter(|note| one.kind == Kind::File || note.qualified == one.qualified);
        let says = |Note { qualified, author, text, .. }: &Note| match qualified.as_str() {
            "" => format!("{author}: {text}"),
            _ => format!("{author} on {qualified}: {text}"),
        };
        Ok(of.map(says).collect())
    }

    /// All that was noted of what is in `within`, a path from the root: of all where it is empty.
    pub(crate) fn every_note(self, within: &str) -> Result<Vec<Noted>> {
        let store = &self.0.store;
        let mut places = BTreeMap::new();
        let mut noted = Vec::new();
        let inside = |path: &str| {
            within.is_empty()
                || path == within
                || path.strip_prefix(within).is_some_and(|rest| rest.starts_with('/'))
        };
        for note in store.notes().find_all()?.into_iter().filter(|note| inside(&note.path)) {
            if !places.contains_key(&note.path) {
                let there = store.declarations().find_in_file(&note.path)?;
                let names = there.into_iter().map(|one| one.qualified);
                places.insert(note.path.clone(), names.collect::<BTreeSet<String>>());
            }
            let gone = !places[&note.path].contains(&note.qualified);
            noted.push(Noted { of: note.anchor(), author: note.author, text: note.text, gone });
        }
        Ok(noted)
    }

    /// The code of `one`, each line with its number; none of a whole file.
    pub(crate) fn code(self, one: &Declaration) -> Result<String> {
        if one.kind == Kind::File {
            return Ok(String::new());
        }
        Ok(self.0.folder.numbered(&one.path, one.lines.into())? + "\n")
    }
}
