use std::collections::{BTreeMap, BTreeSet};

use crate::Index;
use anyhow::{Result, ensure};
use store::{Note, Symbol, Symbols, mention, note, symbol, usage};

use crate::found::{Around, Noted, Use};

/// Who looks things up in an index.
#[derive(Clone, Copy)]
pub(crate) struct Reader<'a>(pub(crate) &'a Index);

impl Reader<'_> {
    /// The `max` things that `question` is most about.
    pub(crate) fn about(self, question: &str, max: u32) -> Result<Symbols> {
        let found = self.0.about(question, max as usize)?;
        ensure!(!found.is_empty(), "nothing here is about that: ask in other words");
        Ok(found)
    }

    /// What is called `name`. A path is as written where who asks is, and what something is in as any language does.
    pub(crate) fn one(self, name: &str) -> Result<Symbol> {
        let name = name.replace("::", ".");
        let (path, own) =
            name.rsplit_once(':').map_or((name.as_str(), None), |(path, own)| (path, Some(own)));
        let full = self.0.folder.existing(path).ok();
        let name = match (full, own) {
            (Some(path), Some(own)) => format!("{path}:{own}"),
            (Some(path), None) => path,
            (None, _) => name,
        };
        symbol::db::one(&self.0.store, &name)
    }

    /// The `max` things that are most like `one`, by what is written in them: of its kind, where a function
    /// and a method are one.
    pub(crate) fn like(self, one: &Symbol, max: usize) -> Result<Vec<Symbol>> {
        let callable = |one: &Symbol| ["function", "method"].contains(&one.kind.as_str());
        let text = self.0.folder.lines(&one.path, one.lines)?;
        let found = self.0.about(&text, max.saturating_mul(4))?.0.into_iter();
        let found = found.filter(|other| {
            let same = other.kind == one.kind || callable(one) && callable(other);
            same && other.id != one.id && !one.holds(other) && !other.holds(one)
        });
        let found: Vec<Symbol> = found.take(max).collect();
        ensure!(!found.is_empty(), "nothing else here is like `{}`", one.name);
        Ok(found)
    }

    /// What uses `one`.
    pub(crate) fn users(self, one: &Symbol) -> Result<Around> {
        let sure: Vec<Use> = usage::db::of(&self.0.store, one)?.iter().map(Use::by).collect();
        let maybe = mention::db::maybe(&self.0.store, one)?;
        let maybe = maybe.iter().map(|it| Use::of(&it.by, it.line));
        Ok(Around { maybe: maybe.filter(|it| !sure.contains(it)).collect(), sure })
    }

    /// What `one` uses, where that is known.
    pub(crate) fn uses(self, one: &Symbol) -> Result<Vec<Use>> {
        Ok(usage::db::by(&self.0.store, one)?.iter().filter_map(Use::to).collect())
    }

    /// What was noted on `one`: of a file, also on what is in it.
    pub(crate) fn notes(self, one: &Symbol) -> Result<Vec<String>> {
        let all = note::db::of(&self.0.store, &one.path)?;
        let whole = symbol::db::whole(&self.0.store, one)?;
        let of = all.iter().filter(|note| one.kind == "file" || note.symbol == whole);
        let says = |Note { symbol, author, text, .. }: &Note| match symbol.as_str() {
            "" => format!("{author}: {text}"),
            _ => format!("{author} on {symbol}: {text}"),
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
        for note in note::db::every(store)?.0.into_iter().filter(|note| inside(&note.path)) {
            if !places.contains_key(&note.path) {
                let there = symbol::db::of_file(store, &note.path)?;
                let names = there.iter().map(|one| symbol::db::whole(store, one));
                places.insert(note.path.clone(), names.collect::<Result<BTreeSet<String>>>()?);
            }
            let gone = !places[&note.path].contains(&note.symbol);
            noted.push(Noted { of: note.at(), author: note.author, text: note.text, gone });
        }
        Ok(noted)
    }

    /// The code of `one`, with the comments and attributes right above it, each line with its
    /// number; none of a whole file.
    pub(crate) fn code(self, one: &Symbol) -> Result<String> {
        if one.kind == "file" {
            return Ok(String::new());
        }
        Ok(self.0.folder.numbered(&one.path, (one.lead, one.lines.1))? + "\n")
    }
}
