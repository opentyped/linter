use std::collections::{BTreeMap, BTreeSet};

use crate::Index;
use anyhow::{Result, ensure};
use store::{Note, Symbol, file, note, reach, symbol};

use crate::{
    Found, Query,
    explore::explore,
    found::{Around, Place, Reached, Shown, Status, Step, Tests},
    reader::Reader,
};

impl Query {
    /// What `index` has of it.
    ///
    /// # Errors
    ///
    /// When nothing is, or several things are, called as is asked; or the index cannot be read.
    pub fn answer(&self, index: &Index) -> Result<Found> {
        let (reader, store) = (Reader(index), &index.store);
        let places = |found: &[Symbol]| Found::Places(found.iter().map(Place::from).collect());
        Ok(match self {
            Self::Explore { question, max } => {
                Found::Explored(explore(reader, &reader.about(question, *max)?)?)
            }
            Self::About { question, max } => places(&reader.about(question, *max)?),
            Self::Find { name, max } => named(reader, name, *max)?,
            Self::Like { name, max } => places(&reader.like(&reader.one(name)?, *max as usize)?),
            Self::Show { name } => Found::Shown(Box::new(shown(reader, &reader.one(name)?)?)),
            Self::Outline { file } => {
                let found = symbol::db::within(store, &index.folder.existing(file)?)?;
                ensure!(!found.is_empty(), "nothing is declared in {file}");
                places(&found)
            }
            Self::Files { within } => {
                let within = index.folder.existing(within.as_deref().unwrap_or("."))?;
                let found = file::db::under(store, &within)?;
                Found::Files(found.iter().map(|file| file.path.clone()).collect())
            }
            Self::Callers { name } => Found::Around(reader.users(&reader.one(name)?)?),
            Self::Callees { name } => {
                let sure = reader.uses(&reader.one(name)?)?;
                Found::Around(Around { sure, maybe: Vec::new() })
            }
            Self::Impact { name, depth } => {
                let one = reader.one(name)?;
                let found = reach::db::of(store, &one, *depth)?;
                let step =
                    |it: &store::Reached| Step { depth: it.depth, place: (&it.symbol).into() };
                let sure = found.iter().map(step).collect();
                Found::Reached(Reached { sure, maybe: reader.users(&one)?.maybe })
            }
            Self::Affected { files } => Found::Tests(tests(index, files)?),
            Self::Unused { within } => {
                let within = index.folder.existing(within.as_deref().unwrap_or("."))?;
                places(&symbol::db::unused(store, &within)?)
            }
            Self::Notes { within } => Found::Notes(
                reader.every_note(&index.folder.path(within.as_deref().unwrap_or("."))?)?,
            ),
            Self::Note { name, text, by } => noted(reader, &reader.one(name)?, text, by)?,
            Self::Status {} => Found::Status(index.status()?),
        })
    }
}

/// The first `max` that are called `name`, and whether there are more.
fn named(reader: Reader, name: &str, max: u32) -> Result<Found> {
    // One more than is asked for says so.
    let found = symbol::db::named(&reader.0.store, name, max.saturating_add(1))?;
    if found.is_empty() && name.contains(['.', ':']) {
        // It says what it is in.
        return Ok(Found::Places(vec![Place::from(&reader.one(name)?)]));
    }
    ensure!(!found.is_empty(), "nothing is called `{name}`: `*` is any text");
    let places = found.iter().take(max as usize).map(Place::from).collect();
    if found.len() <= max as usize {
        return Ok(Found::Places(places));
    }
    Ok(Found::Most { places, more: format!("these are the first {max}: there are more") })
}

/// Keeps what `by` has to say of `one`.
fn noted(reader: Reader, one: &Symbol, text: &str, by: &str) -> Result<Found> {
    ensure!(!text.trim().is_empty(), "there is nothing to note");
    let symbol = symbol::db::whole(&reader.0.store, one)?;
    let (author, text) = (by.to_owned(), text.to_owned());
    note::db::add(&reader.0.store, &Note { path: one.path.clone(), symbol, author, text })?;
    Ok(Found::Noted { noted: one.place() })
}

fn shown(reader: Reader, one: &Symbol) -> Result<Shown> {
    Ok(Shown {
        place: Place::from(one),
        notes: reader.notes(one)?,
        used_by: reader.users(one)?,
        uses: reader.uses(one)?,
        code: reader.code(one)?,
    })
}

fn tests(index: &Index, files: &[String]) -> Result<Tests> {
    let paths = files.iter().map(|file| index.folder.existing(file)).collect::<Result<Vec<_>>>()?;
    let sure = reach::db::tests(&index.store, &paths, false)?;
    let known: BTreeSet<&String> = sure.iter().collect();
    let mut maybe = reach::db::tests(&index.store, &paths, true)?;
    maybe.retain(|path| !known.contains(path));
    Ok(Tests { sure, maybe })
}

impl Index {
    /// What is indexed.
    fn status(&self) -> Result<Status> {
        let files = file::db::under(&self.store, "")?;
        let mut languages = BTreeMap::new();
        for language in files.iter().filter_map(|file| file.language.clone()) {
            *languages.entry(language).or_default() += 1;
        }
        Ok(Status {
            languages,
            root: self.folder.root.display().to_string(),
            files: files.len(),
            tests: files.iter().filter(|file| file.test).count(),
            declared: symbol::db::count(&self.store)?,
            meaning: self.has_meaning()?,
        })
    }
}
