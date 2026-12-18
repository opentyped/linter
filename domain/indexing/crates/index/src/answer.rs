use std::collections::{BTreeMap, BTreeSet};

use crate::Index;
use anyhow::{Result, ensure};
use store::{Declaration, Dependent, Directory, Note};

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
        let places = |found: &[Declaration]| Found::Places(found.iter().map(Place::from).collect());
        Ok(match self {
            Self::Explore { question, max } => {
                Found::Explored(explore(reader, &reader.about(question, *max)?)?)
            }
            Self::About { question, max } => places(&reader.about(question, *max)?),
            Self::Find { name, max } => named(reader, name, *max)?,
            Self::Like { name, max } => places(&reader.like(&reader.one(name)?, *max as usize)?),
            Self::Show { name } => Found::Shown(Box::new(shown(reader, &reader.one(name)?)?)),
            Self::Outline { file } => {
                let found = store.declarations().find_outline(&index.folder.existing(file)?)?;
                ensure!(!found.is_empty(), "nothing is declared in {file}");
                places(&found)
            }
            Self::Files { within } => {
                let within = index.folder.existing(within.as_deref().unwrap_or("."))?;
                let found = store.files().find_under(&Directory::from(within))?;
                Found::Files(found.iter().map(|file| file.path.clone()).collect())
            }
            Self::Callers { name } => Found::Around(reader.users(&reader.one(name)?)?),
            Self::Callees { name } => {
                let sure = reader.uses(&reader.one(name)?)?;
                Found::Around(Around { sure, maybe: Vec::new() })
            }
            Self::Impact { name, depth } => {
                let one = reader.one(name)?;
                let found = store.reach().find_dependents(&one, *depth)?;
                let step =
                    |it: &Dependent| Step { depth: it.depth, place: (&it.declaration).into() };
                let sure = found.iter().map(step).collect();
                Found::Reached(Reached { sure, maybe: reader.users(&one)?.maybe })
            }
            Self::Affected { files } => Found::Tests(tests(index, files)?),
            Self::Unused { within } => {
                let within = index.folder.existing(within.as_deref().unwrap_or("."))?;
                places(&store.declarations().find_unused(&Directory::from(within))?)
            }
            Self::Notes { within } => Found::Notes(reader.every_note(&Directory::from(
                index.folder.path(within.as_deref().unwrap_or("."))?,
            ))?),
            Self::Note { name, text, by } => noted(reader, &reader.one(name)?, text, by)?,
            Self::Status {} => Found::Status(index.status()?),
        })
    }
}

/// The first `max` that are called `name`, and whether there are more.
fn named(reader: Reader, name: &str, max: u32) -> Result<Found> {
    // One more than is asked for says so.
    let found = reader.0.store.declarations().find_called(name, max.saturating_add(1))?;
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
fn noted(reader: Reader, one: &Declaration, text: &str, by: &str) -> Result<Found> {
    ensure!(!text.trim().is_empty(), "there is nothing to note");
    let (path, qualified) = (one.path.clone(), one.qualified.clone());
    let (author, text) = (by.to_owned(), text.to_owned());
    reader.0.store.notes().add(&Note { path, qualified, author, text })?;
    Ok(Found::Noted { noted: one.place() })
}

fn shown(reader: Reader, one: &Declaration) -> Result<Shown> {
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
    let sure = index.store.reach().find_tests(&paths)?;
    let known: BTreeSet<&String> = sure.iter().collect();
    let mut maybe = index.store.reach().find_tests_calling(&paths)?;
    maybe.retain(|path| !known.contains(path));
    Ok(Tests { sure, maybe })
}

impl Index {
    /// What is indexed.
    fn status(&self) -> Result<Status> {
        let files = self.store.files().find_under(&Directory::default())?;
        let mut languages = BTreeMap::new();
        for language in files.iter().filter_map(|file| file.language.clone()) {
            *languages.entry(language).or_default() += 1;
        }
        Ok(Status {
            languages,
            root: self.folder.root.display().to_string(),
            files: files.len(),
            tests: files.iter().filter(|file| file.test).count(),
            declared: self.store.declarations().count()?,
            meaning: self.has_meaning()?,
        })
    }
}
