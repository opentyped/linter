use std::collections::BTreeSet;

use sdk::{Refusal, Setting};
use text::Case;

/// What may be in a directory.
#[derive(Default)]
pub(crate) struct Contents {
    pub(crate) entries: Vec<Entry>,
    /// And what the directory around may have.
    pub(crate) again: bool,
    /// And anything else.
    pub(crate) any: bool,
}

/// A file or directory that may be there.
pub(crate) struct Entry {
    /// Names, with at most one `*`.
    names: Vec<String>,
    case: Option<Case>,
    words: Option<usize>,
    /// How many a directory holds at the least, files and directories.
    least: Option<usize>,
    pub(crate) required: bool,
    /// What may be in it: a directory has this, a file nothing.
    pub(crate) contents: Option<Contents>,
}

impl Contents {
    /// What is inside the braces of `setting`.
    pub(crate) fn read(setting: &Setting) -> Result<Self, Refusal> {
        let mut contents = Self::default();
        for inner in setting.inside() {
            match inner.name() {
                "again" => contents.again = true,
                "any" => contents.any = true,
                "file" | "directory" => contents.entries.push(Entry::read(inner)?),
                other => {
                    return Err(
                        format!("a directory has a `file` or `directory`, not `{other}`").into()
                    );
                }
            }
        }
        if contents.entries.is_empty() && !contents.again && !contents.any {
            return Err(format!(
                "`{}` does not say what is in it: `any` is anything",
                setting.name()
            )
            .into());
        }
        Ok(contents)
    }
}

impl Entry {
    fn read(setting: &Setting) -> Result<Self, Refusal> {
        let (directory, names) = (setting.name() == "directory", setting.texts()?);
        if names.is_empty() {
            return Err(format!("`{}` takes the names it may have", setting.name()).into());
        }
        if let Some(odd) = names.iter().find(|name| name.matches('*').count() > 1) {
            return Err(format!("`{odd}` has more than one `*`").into());
        }
        let contents = if directory { Some(Contents::read(setting)?) } else { None };
        let case: Option<Case> = setting.property("case")?;
        let words: Option<usize> = setting.property("words")?;
        if (case.is_some() || words.is_some()) && !names.iter().any(|name| name.contains('*')) {
            return Err(
                format!("`{}` has no `*` for `case=` or `words=` to be of", names[0]).into()
            );
        }
        let least: Option<usize> = setting.property("least")?;
        if least.is_some() && !directory {
            return Err(format!(
                "`{}` is a file, and holds nothing for `least=` to count",
                names[0]
            )
            .into());
        }
        let required: Option<bool> = setting.property("required")?;
        Ok(Self { names, case, words, least, required: required.unwrap_or_default(), contents })
    }

    /// Whether `name` is one of its, and how much of it is as written, without what `*` is.
    pub(crate) fn is(&self, name: &str, directory: bool) -> Option<usize> {
        if directory != self.contents.is_some() {
            return None;
        }
        let stars = self.names.iter().filter_map(|one| star(one, name));
        stars.map(|star| name.len() - star.len()).max()
    }

    /// What is wrong with how `name`, one of its, is called.
    pub(crate) fn misnamed(&self, name: &str) -> Option<String> {
        let stars = self.names.iter().filter_map(|one| star(one, name));
        let star = stars.min_by_key(|star| star.len()).filter(|star| !star.is_empty())?;
        // A file that `*` is all of is called what it is before its extension: `lib` is `lib.rs`.
        let whole = self.contents.is_none() && self.names.iter().any(|one| one.ends_with('*'));
        let end = star.rsplit_once('.').filter(|(stem, _)| whole && !stem.is_empty());
        let star = end.map_or(star, |(stem, _)| stem);
        if let Some(case) = self.case.filter(|case| !case.holds(star)) {
            return Some(format!("`{star}` is not called `{}`", case.write(star)));
        }
        let count = text::words(star).len();
        let most = self.words.filter(|most| count > *most)?;
        Some(format!("`{star}` is {count} words, more than {most}"))
    }

    /// What is wrong with how few a directory of its holds: `held` is what is in it, by its paths from it.
    pub(crate) fn scant(&self, held: &[&str]) -> Option<String> {
        let names: BTreeSet<&str> = held.iter().filter_map(|path| path.split('/').next()).collect();
        let least = self.least.filter(|least| names.len() < *least)?;
        Some(format!("holds {}, fewer than {least}", names.len()))
    }

    /// Its names, for a message: a directory's end in `/`.
    pub(crate) fn said(&self) -> String {
        let end = if self.contents.is_some() { "/" } else { "" };
        self.names.iter().map(|name| format!("`{name}{end}`")).collect::<Vec<_>>().join(", ")
    }
}

/// What `*` in `pattern` stands for in `name`, when that is one of it; nothing without a `*`.
fn star<'a>(pattern: &str, name: &'a str) -> Option<&'a str> {
    let Some((start, end)) = pattern.split_once('*') else {
        return (pattern == name).then_some("");
    };
    name.strip_prefix(start)?.strip_suffix(end).filter(|star| !star.is_empty())
}
