use anyhow::{Result, ensure};
use index::Index;
use store::{Note, Symbol, Symbols, call, note, symbol, usage};

use crate::found::{Around, Use};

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

    /// What is called `name`. A path is as written where who asks is.
    pub(crate) fn one(self, name: &str) -> Result<Symbol> {
        let (path, own) =
            name.rsplit_once(':').map_or((name, None), |(path, own)| (path, Some(own)));
        let full = self.0.folder.existing(path).ok();
        let name = match (full, own) {
            (Some(path), Some(own)) => format!("{path}:{own}"),
            (Some(path), None) => path,
            (None, _) => name.to_owned(),
        };
        symbol::db::one(&self.0.store, &name)
    }

    /// What uses `one`.
    pub(crate) fn users(self, one: &Symbol) -> Result<Around> {
        let sure: Vec<Use> = usage::db::of(&self.0.store, one)?.iter().map(Use::by).collect();
        let maybe = call::db::maybe(&self.0.store, one)?;
        let maybe = maybe.iter().map(|call| Use::of(&call.by, call.line));
        Ok(Around { maybe: maybe.filter(|it| !sure.contains(it)).collect(), sure })
    }

    /// What `one` uses, where that is known.
    pub(crate) fn uses(self, one: &Symbol) -> Result<Vec<Use>> {
        Ok(usage::db::by(&self.0.store, one)?.iter().filter_map(Use::to).collect())
    }

    /// What was noted on `one`: of a file, also on what is in it.
    pub(crate) fn notes(self, one: &Symbol) -> Result<Vec<String>> {
        let all = note::db::of(&self.0.store, &one.path)?;
        let of = all.iter().filter(|note| one.kind == "file" || note.symbol == one.name);
        let says = |Note { symbol, author, text, .. }: &Note| match symbol.as_str() {
            "" => format!("{author}: {text}"),
            _ => format!("{author} on {symbol}: {text}"),
        };
        Ok(of.map(says).collect())
    }

    /// The code of `one`, each line with its number; none of a whole file.
    pub(crate) fn code(self, one: &Symbol) -> Result<String> {
        if one.kind == "file" {
            return Ok(String::new());
        }
        let lines = self.0.folder.lines(&one.path, one.lines)?;
        let lines = (one.lines.0..).zip(lines.lines());
        let lines: Vec<String> = lines.map(|(at, line)| format!("{at}\t{line}")).collect();
        Ok(lines.join("\n") + "\n")
    }
}
