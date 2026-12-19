//! The languages code is read in.

use std::{slice, sync::Arc};

use anyhow::{Context as _, Result, ensure};
use download::Cache;
use hash::Sha256;
use include_dir::{Dir, File, include_dir};
use lang::{Definition, Language, definition::Packaging};
use packaging::Pack;
use wasm::{
    module::{Location, Pin},
    runtime::Engine,
};

use crate::{Entry, Root};

/// The files of the definitions a program was built with, as they were then: what each names may
/// be beside it.
static DEFINITIONS: Dir = include_dir!("$LANGUAGES");

/// The languages code is read in, in their order, and what reads their packages.
#[derive(Default)]
pub struct Languages {
    /// Each of them.
    all: Vec<Arc<Language>>,
    /// What reads the manifests of those that have packages.
    pub(crate) packs: Vec<Arc<Pack>>,
}

impl Languages {
    /// Those of `definitions`, each with where its file is, loaded in `runtime`: what they name is
    /// had from under `root`, or from `cache`.
    ///
    /// # Errors
    ///
    /// When one is there twice, or something of it does not load.
    pub fn load(
        definitions: Vec<(Location, Definition)>,
        root: &Root,
        cache: &Cache,
        runtime: &Engine,
    ) -> Result<Self> {
        let mut languages = Self::default();
        for (location, definition) in definitions {
            let name = &definition.name;
            let twice = languages.all.iter().any(|known| known.definition.name == *name);
            ensure!(!twice, "`{name}` is there twice: {location} is another file of it");
            // What it names is beside its file.
            let module = |module: &str, sha256: Option<&str>| {
                let pin = Pin::new(location.beside(module), sha256.map(str::parse).transpose()?);
                pin.with_context(|| format!("{location} gives no sha256 of {module}"))?
                    .load(&root.directory, cache)
            };
            languages.add(definition, runtime, module)?;
        }
        Ok(languages)
    }

    /// Those of the definitions a program was built with that some file of `entries` is written
    /// in, each at the path its file had then, loaded in `runtime`: what they name is had from
    /// under `root`, or from `cache`.
    ///
    /// # Errors
    ///
    /// When a file of them is no definition, or something of one does not load.
    pub fn builtin(
        entries: &[Entry],
        root: &Root,
        cache: &Cache,
        runtime: &Engine,
    ) -> Result<Self> {
        let read = |file: &File| -> Result<(Location, Definition)> {
            let name = file.path().display();
            let text = file.contents_utf8().with_context(|| format!("{name} is no text"))?;
            let definition = text.parse::<Definition>().with_context(|| name.to_string())?;
            Ok((Location::from(format!("{}/{name}", env!("LANGUAGES")).as_str()), definition))
        };
        let mut definitions: Vec<_> = DEFINITIONS.files().map(read).collect::<Result<_>>()?;
        let files: Vec<&str> = entries.iter().filter_map(Entry::file).collect();
        definitions.retain(|(_, definition)| files.iter().any(|path| definition.reads(path)));
        Self::load(definitions, root, cache, runtime)
    }

    /// What changes whenever a definition a program was built with does.
    #[must_use]
    pub fn fingerprint() -> Sha256 {
        fingerprint(&DEFINITIONS)
    }

    /// Has the language of `definition` be one of them, loaded in `runtime`, with the bytes of
    /// each module it names, as `module` has them by their SHA-256.
    fn add(
        &mut self,
        definition: Definition,
        runtime: &Engine,
        module: impl Fn(&str, Option<&str>) -> Result<Vec<u8>>,
    ) -> Result<()> {
        let language = Language::new(runtime, definition, |name, sha| module(name, Some(sha)))?;
        if let Some(Packaging { module: name, sha256, .. }) = language.definition.package.as_ref() {
            let pack =
                Pack::load(runtime, &module(name, sha256.as_deref())?, Arc::clone(&language));
            self.packs.push(Arc::new(pack.with_context(|| name.clone())?));
        }
        self.all.push(language);
        Ok(())
    }

    /// Each of them, in their order.
    pub fn iter(&self) -> slice::Iter<'_, Arc<Language>> {
        self.all.iter()
    }

    /// The one that reads the file at `path`: the first that does.
    #[must_use]
    pub fn reading(&self, path: &str) -> Option<&Arc<Language>> {
        self.all.iter().find(|language| language.definition.reads(path))
    }
}

/// Each of them, in their order.
impl<'a> IntoIterator for &'a Languages {
    type Item = &'a Arc<Language>;
    type IntoIter = slice::Iter<'a, Arc<Language>>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

/// What changes whenever a file of `definitions` does: each file's bytes, told apart from the next.
fn fingerprint(definitions: &Dir) -> Sha256 {
    Sha256::of_parts(definitions.files().map(File::contents))
}

#[cfg(test)]
mod tests {
    use include_dir::{Dir, DirEntry, File};

    use super::fingerprint;

    /// Bytes moved from one definition to the next change the fingerprint: with the files run together, `ab`, `c`
    /// and `a`, `bc` were one.
    #[test]
    fn tells_bytes_moved_between_files() {
        const ONE: [DirEntry; 2] =
            [DirEntry::File(File::new("a.toml", b"ab")), DirEntry::File(File::new("b.toml", b"c"))];
        const TWO: [DirEntry; 2] =
            [DirEntry::File(File::new("a.toml", b"a")), DirEntry::File(File::new("b.toml", b"bc"))];
        assert_ne!(fingerprint(&Dir::new("", &ONE)), fingerprint(&Dir::new("", &TWO)));
    }
}
