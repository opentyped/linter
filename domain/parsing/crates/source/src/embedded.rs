//! Immutable definitions shared by project selection and offline parsing.
use std::sync::OnceLock;

use anyhow::{Context as _, Result};
use include_dir::{Dir, File, include_dir};
use lang::Definition;
use wasm::module::Location;

use crate::Entry;

pub(super) static DEFINITIONS: Dir = include_dir!("$LANGUAGES");

/// The parsed definition answers file selection. The grammar needs its own owned copy.
pub(super) struct Embedded {
    pub location: Location,
    pub definition: Definition,
    text: &'static str,
}

impl Embedded {
    pub(super) fn new(location: Location, text: &'static str) -> Result<Self> {
        Ok(Self { location, definition: text.parse()?, text })
    }

    fn read(file: &'static File<'static>) -> Result<Self> {
        let name = file.path().display();
        let text = file.contents_utf8().with_context(|| format!("{name} is no text"))?;
        let location = Location::from(format!("{}/{name}", env!("LANGUAGES")).as_str());
        Self::new(location, text).with_context(|| name.to_string())
    }

    /// Check every definition in embedded order before serving even the first match.
    pub(super) fn all() -> Result<&'static [Self]> {
        static ALL: OnceLock<Vec<Embedded>> = OnceLock::new();
        if let Some(all) = ALL.get() {
            return Ok(all);
        }
        let items = DEFINITIONS.files().map(Self::read).collect::<Result<_>>()?;
        Ok(ALL.get_or_init(|| items))
    }

    pub(super) fn applies(&self, entries: &[Entry]) -> bool {
        entries.iter().filter_map(Entry::file).any(|path| self.definition.reads(path))
    }

    pub(super) fn selected(entries: &[Entry]) -> Result<impl Iterator<Item = &'static Self> + '_> {
        Ok(Self::all()?.iter().filter(|item| item.applies(entries)))
    }

    pub(super) fn for_grammar(&self) -> Result<Definition> {
        self.text.parse()
    }
}
