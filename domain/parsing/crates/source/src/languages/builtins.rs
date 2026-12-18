//! The languages a program was built with.

use anyhow::{Context as _, Result};
use include_dir::{Dir, File, include_dir};
use lang::Definition;

use crate::{Sha256, wasm::Location};

/// The files of the definitions a program was built with, as they were then: what each names may
/// be beside it.
static FILES: Dir = include_dir!("$LANGUAGES");

/// The definitions of the languages a program was built with, each with where its file was.
pub struct Builtins(Vec<(Location, Definition)>);

impl Builtins {
    /// What changes whenever one of them does.
    #[must_use]
    pub fn fingerprint() -> Sha256 {
        Sha256::of(&FILES.files().flat_map(File::contents).copied().collect::<Vec<u8>>())
    }

    /// Each of them.
    ///
    /// # Errors
    ///
    /// When one of their files is no definition.
    pub fn read() -> Result<Self> {
        let read = |file: &File| {
            let name = file.path().display();
            let text = file.contents_utf8().with_context(|| format!("{name} is no text"))?;
            let definition = text.parse::<Definition>().with_context(|| name.to_string())?;
            let location = Location::from(format!("{}/{name}", env!("LANGUAGES")).as_str());
            Ok((location, definition))
        };
        FILES.files().map(read).collect::<Result<_>>().map(Self)
    }

    /// Those that some of `files` are written in.
    #[must_use]
    pub fn taking(self, files: &[String]) -> Vec<(Location, Definition)> {
        let taken = |(_, definition): &(Location, Definition)| {
            files.iter().any(|path| definition.reads(path))
        };
        self.0.into_iter().filter(taken).collect()
    }
}
