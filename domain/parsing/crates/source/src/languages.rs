//! The languages code is read in.

use std::{
    collections::BTreeMap,
    slice,
    sync::{Arc, LazyLock},
};

use anyhow::{Context as _, Result, ensure};
use download::Cache;
use hash::Sha256;
use include_dir::{Dir, File, include_dir};
use lang::{Definition, Language, Parser, Unit, definition::Packaging};
use packaging::Pack;
use wasm::{
    module::{Location, Pin},
    runtime::Engine,
};

use crate::{Entry, Root};

/// The files of the definitions a program was built with, as they were then: what each names may
/// be beside it.
static DEFINITIONS: Dir = include_dir!("$LANGUAGES");

pub(super) fn definitions() -> Result<Vec<(Location, Definition)>> {
    let read = |file: &File| -> Result<(Location, Definition)> {
        let name = file.path().display();
        let text = file.contents_utf8().with_context(|| format!("{name} is no text"))?;
        let definition = text.parse::<Definition>().with_context(|| name.to_string())?;
        Ok((Location::from(format!("{}/{name}", env!("LANGUAGES")).as_str()), definition))
    };
    DEFINITIONS.files().map(read).collect()
}

pub(super) fn applies(entries: &[Entry], definition: &Definition) -> bool {
    entries.iter().filter_map(Entry::file).any(|path| definition.reads(path))
}

pub(super) fn reader_error(language: &str) -> error::Error {
    error::Error::failed_precondition(format!("cannot load the {language} package reader"))
        .with_reason("package_reader")
        .with("language", language)
}

fn grammar(
    runtime: &Engine,
    definition: Definition,
    load: impl Fn(&str, Sha256) -> Result<Vec<u8>>,
) -> Result<Arc<Language>> {
    let language = definition.name.clone();
    let result = Language::new(runtime, definition, |name, digest| {
        load(name, digest).map_err(|cause| grammar_module(&language, cause))
    });
    result.map_err(|cause| {
        if cause.is::<error::Error>() {
            return cause;
        }
        cause.context(
            error::Error::failed_precondition(format!("cannot initialize the {language} grammar. Check the parser version and language definition."))
                .with_reason("grammar_definition")
                .with("language", language),
        )
    })
}

fn grammar_module(language: &str, cause: anyhow::Error) -> anyhow::Error {
    use error::{Error, Kind};
    let kind = if let Some(known) = cause.downcast_ref::<Error>() {
        known.kind
    } else if let Some(io) = cause.downcast_ref::<std::io::Error>() {
        crate::root::read_kind(io.kind())
    } else {
        Kind::FailedPrecondition
    };
    let help = match kind {
        Kind::Unavailable | Kind::DeadlineExceeded => {
            "Check network access and the local cache, then retry."
        }
        Kind::ResourceExhausted => "Check download size and rate limits.",
        Kind::NotFound => "Check the parser location or reinstall the language files.",
        Kind::PermissionDenied => "Check access to the parser and the local cache.",
        _ => "Check the configured parser file and its SHA-256 digest.",
    };
    cause.context(
        kind.message(format!("cannot load the {language} grammar. {help}"))
            .with_reason("grammar_module")
            .with("language", language),
    )
}

fn pinned(location: Location, digest: Sha256) -> Result<Vec<u8>> {
    match location {
        Location::Address(_) => Cache::locate()?.get(digest),
        Location::File(path) => {
            let bytes = std::fs::read(&path).with_context(|| path)?;
            digest.check(&bytes)?;
            Ok(bytes)
        }
    }
}

/// Module resolution and execution context for a single language selection.
pub(super) struct Loader<'a> {
    pub root: &'a Root,
    pub cache: &'a Cache,
    pub runtime: &'a Engine,
}

/// The languages code is read in, in their order, and what reads their packages.
#[derive(Default)]
pub struct Languages {
    /// Each of them.
    all: Vec<Arc<Language>>,
    /// What reads the manifests of those that have packages.
    pub(crate) packs: Vec<Arc<Pack>>,
}

impl Languages {
    /// The exact TOML embedded at build time, if it matches the project's locked digest.
    #[must_use]
    pub fn embedded(digest: Sha256) -> Option<&'static [u8]> {
        static BY_DIGEST: LazyLock<BTreeMap<Sha256, &[u8]>> = LazyLock::new(|| {
            DEFINITIONS
                .files()
                .map(|file| {
                    let bytes = file.contents();
                    (Sha256::of(bytes), bytes)
                })
                .collect()
        });
        BY_DIGEST.get(&digest).copied()
    }

    pub(super) fn marks(&self) -> impl Iterator<Item = &String> {
        self.iter().flat_map(|language| &language.definition.installed)
    }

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
        let loader = Loader { root, cache, runtime };
        let mut languages = Self::default();
        for (location, definition) in definitions {
            languages.add(&location, definition, &loader, None)?;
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
        Self::load(Self::selected(entries)?, root, cache, runtime)
    }

    /// Parse individual files without package readers or downloads. The returned
    /// reader reuses its parser and pinned grammars, and returns `None` for an
    /// unknown extension or an error if loading or parsing fails.
    pub fn offline() -> impl FnMut(&str, &str) -> Result<Option<Unit>> {
        let mut languages = Self::default();
        let mut active = None;
        move |path, text| {
            let (engine, parser) = if let Some(pair) = &mut active {
                pair
            } else {
                let engine = wasm::runtime::start()?;
                let parser = Parser::new(&engine)?;
                active.insert((engine, parser))
            };
            let Some(language) = languages.cached(path, engine)? else { return Ok(None) };
            parser.read(&language, path.rsplit('/').next().unwrap_or_default(), text).map(Some)
        }
    }

    fn cached(&mut self, path: &str, runtime: &Engine) -> Result<Option<Arc<Language>>> {
        if let Some(language) = self.reading(path) {
            return Ok(Some(Arc::clone(language)));
        }
        let mut builtins = definitions()?.into_iter();
        let Some((location, definition)) = builtins.find(|(_, item)| item.reads(path)) else {
            return Ok(None);
        };
        let language =
            grammar(runtime, definition, |module, digest| pinned(location.beside(module), digest))?;
        self.all.push(Arc::clone(&language));
        Ok(Some(language))
    }

    pub(super) fn selected(entries: &[Entry]) -> Result<Vec<(Location, Definition)>> {
        let mut definitions = definitions()?;
        definitions.retain(|(_, definition)| applies(entries, definition));
        Ok(definitions)
    }

    /// What changes whenever a definition a program was built with does.
    #[must_use]
    pub fn fingerprint() -> Sha256 {
        fingerprint(&DEFINITIONS)
    }

    /// A previous grammar is valid only for the same embedded definition and engine.
    pub(super) fn add(
        &mut self,
        location: &Location,
        definition: Definition,
        loader: &Loader<'_>,
        previous: Option<&Arc<Language>>,
    ) -> Result<Arc<Language>> {
        let Loader { root, cache, runtime } = *loader;
        let name = &definition.name;
        let twice = self.all.iter().any(|known| known.definition.name == *name);
        ensure!(!twice, "`{name}` is there twice: {location} is another file of it");
        let module = |module: &str, sha256: Option<Sha256>| {
            let pin = Pin::new(location.beside(module), sha256)
                .with_context(|| format!("{location} gives no sha256 of {module}"))?;
            root.load_module(&pin, cache)
        };
        let language = match previous {
            Some(grammar) => Arc::clone(grammar),
            None => grammar(runtime, definition, |name, sha| module(name, Some(sha)))?,
        };
        // Development packs can be rebuilt independently of the embedded grammar.
        if let Some(Packaging { module: name, sha256, .. }) = language.definition.package.as_ref() {
            let pack = module(name, *sha256)
                .and_then(|bytes| Pack::load(runtime, &bytes, Arc::clone(&language)))
                .with_context(|| name.clone())
                .with_context(|| reader_error(&language.definition.name))?;
            self.packs.push(Arc::new(pack));
        }
        self.all.push(Arc::clone(&language));
        Ok(language)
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

#[cfg(test)]
mod failures {
    use super::*;
    use error::{Error, Kind};

    #[test]
    fn grammar_failure_identifies_the_language_and_preserves_private_causes() -> Result<()> {
        let runtime = wasm::runtime::start()?;
        for (load, expected, reason) in [
            (1, Kind::NotFound, "grammar_module"),
            (2, Kind::Unavailable, "grammar_module"),
            (3, Kind::FailedPrecondition, "grammar_module"),
            (4, Kind::FailedPrecondition, "grammar_definition"),
        ] {
            let definition = include_str!("../../../languages/python.toml").parse()?;
            let result = grammar(&runtime, definition, |_, _| match load {
                1 => Err(std::io::Error::new(std::io::ErrorKind::NotFound, "private-path").into()),
                2 => Err(Error::unavailable("private-address").into()),
                3 => anyhow::bail!("private-digest"),
                _ => Ok(b"invalid".to_vec()),
            });
            let failure = Error::from(result.err().context("unexpected grammar success")?);
            assert_eq!(failure.kind, expected);
            assert_eq!(failure.reason.as_deref(), Some(reason));
            assert_eq!(failure.details.metadata["language"], "python");
            assert!(failure.message.contains("python"));
            assert!(!failure.message.contains("private"));
            if load == 1 {
                assert!(failure.find::<std::io::Error>().is_some());
            }
        }
        Ok(())
    }
}
