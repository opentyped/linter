use std::{
    collections::BTreeMap,
    error::Error,
    fmt::{self, Display, Formatter},
    fs,
    io::ErrorKind,
    path::Path,
};

use anyhow::{Context as _, Result, bail, ensure};
use download::Cache;
use hash::Sha256;
use lang::Definition;
use source::{Entries, Repository, Root};
use spec::{Added, Address, DigestMap, Literal, Lock, Module, Spec, Stored};
use wasm::module::{Location, PinMap};

use crate::{
    catalog::{Catalog, Entry, Kind},
    database::{self, DATABASE},
    upgrade::OLD_SPEC,
};

/// What is kept of a repository in `arch/`: the text of its spec, and beside it the files of what that is locked to
/// and what was accepted; with where the repository is.
pub struct Arch {
    /// Where it is.
    pub root: Root,
    /// Its spec's text.
    text: String,
    /// What was fetched of what its spec names.
    pub(crate) cache: Cache,
}

impl Arch {
    /// Prepares a spec at exactly `directory` for pinning without reading or writing a spec.
    ///
    /// # Errors
    ///
    /// When the directory cannot be resolved or is not a directory.
    pub fn proposed(directory: &Path, cache: &Cache, text: String) -> Result<Self> {
        let directory =
            directory.canonicalize().with_context(|| directory.display().to_string())?;
        ensure!(directory.is_dir(), "{} is not a directory", directory.display());
        let root = Root { directory: directory.clone(), here: directory };
        Ok(Self { root, text, cache: cache.clone() })
    }

    /// That of the repository `directory` is in: the nearest above it, or itself, that has an `arch/arch.spec`.
    /// What its spec names is fetched into `cache`.
    ///
    /// # Errors
    ///
    /// When there is none.
    pub fn open(directory: &Path, cache: &Cache) -> Result<Self> {
        let none = || {
            let place = directory.display();
            format!(
                "no {} in {place} or above: run the start_new or start_existing workflow to create one",
                Spec::FILE
            )
        };
        Self::find(directory, cache)?.with_context(none)
    }

    /// The same, or nothing.
    ///
    /// # Errors
    ///
    /// When its spec cannot be read, or is where it was before 0.1.4.
    pub fn find(directory: &Path, cache: &Cache) -> Result<Option<Self>> {
        let Some(root) = Root::nearest(directory, |above| above.join(Spec::FILE).is_file())? else {
            let old = Root::nearest(directory, |above| above.join(OLD_SPEC).is_file())?.is_some();
            ensure!(!old, "{OLD_SPEC} is in arch/ since 0.1.4: `linter upgrade` moves it");
            return Ok(None);
        };
        let text = root.text(Spec::FILE)?;
        Ok(Some(Self { root, text, cache: cache.clone() }))
    }

    /// Writes a spec to begin with in `directory`, in the languages of its files, from `catalog`, and locks it: the
    /// modules of the release as it was built with them, the others as they answer. Nothing is written when one of
    /// them does not, not even `arch/`.
    ///
    /// # Errors
    ///
    /// When there is one here or above, no file is in a language of `catalog`, or what it names cannot be had.
    pub fn init(directory: &Path, catalog: &Catalog, cache: &Cache) -> Result<Self> {
        let directory =
            directory.canonicalize().with_context(|| directory.display().to_string())?;
        let has_spec = |above: &Path| above.join(Spec::FILE).exists();
        if let Some(Root { directory: root, .. }) = Root::nearest(&directory, has_spec)? {
            ensure!(root != directory, "there is an {} already", Spec::FILE);
            bail!("there is an {} above, in {}", Spec::FILE, root.display());
        }
        let Entries { all, .. } = Repository::open(&directory)?.entries(&directory)?;
        let text = beginning(&all, catalog)?;
        let root = Root { directory: directory.clone(), here: directory };
        let arch = Self { root, text, cache: cache.clone() };
        // What it names is had before anything is written, and its lock kept after it: no lock is of no spec.
        let lock = arch.pin(&catalog.digests())?;
        write(&arch.root.directory, Spec::FILE, &arch.text)?;
        arch.save(&lock)?;
        Ok(arch)
    }

    /// Its spec's text.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Reads the database record for `T`, falling back to its legacy file only when absent.
    ///
    /// # Errors
    ///
    /// When it is there, but cannot be read, or does not read as a `T`.
    pub fn read<T: Stored>(&self) -> Result<Option<T>> {
        Ok(read_with_path(&self.root.directory)?.map(|(value, _)| value))
    }

    /// Replaces only the database record for `T`.
    ///
    /// # Errors
    ///
    /// When it cannot be written.
    pub fn save<T: Stored>(&self, file: &T) -> Result<()> {
        database::save(&self.root.directory, T::FILE, &file.to_string()).context(DATABASE)
    }

    /// What its spec is locked to: the lock of its very text, or why there is none.
    ///
    /// # Errors
    ///
    /// When the stored lock cannot be read.
    pub fn locked(&self) -> Result<Result<Lock, NoLock>> {
        let Some(lock) = self.read::<Lock>()? else { return Ok(Err(NoLock::Missing)) };
        let same = lock.spec() == Sha256::of(self.text.as_bytes());
        Ok(if same { Ok(lock) } else { Err(NoLock::Changed) })
    }

    /// Pins its spec as it is: the lock of its text, with each URL it names as `known` has it, and only the others
    /// as they answer now. [`Self::save`] keeps it.
    ///
    /// # Errors
    ///
    /// When the spec does not read, or a URL does not answer.
    pub fn pin(&self, known: &DigestMap) -> Result<Lock> {
        let spec = self.text.parse::<Spec>()?.finished()?;
        let mut digests = DigestMap::default();
        for url in spec.modules().map(Module::address) {
            let Ok(address) = url.parse::<download::Address>() else { continue };
            let digest = match known.get(url) {
                Some(digest) => digest,
                None => self.cache.keep(&address.fetch()?)?,
            };
            digests.keep(url, digest);
        }
        Ok(Lock::new(Sha256::of(self.text.as_bytes()), digests))
    }

    /// Writes `text` as its spec, when it is another; whether it was.
    ///
    /// # Errors
    ///
    /// When `arch.spec` cannot be written.
    pub fn rewrite(&mut self, text: String) -> Result<bool> {
        if text == self.text {
            return Ok(false);
        }
        write(&self.root.directory, Spec::FILE, &text)?;
        self.text = text;
        Ok(true)
    }

    /// Has its spec name each of `entries`, beside what it names already; those it did not name yet. It may use them
    /// before, and others it still lacks. All are named, or none.
    ///
    /// # Errors
    ///
    /// When the spec does not read with them, names another language of one's name, or cannot be written.
    pub fn add<'e>(&mut self, entries: &[&'e Entry]) -> Result<Vec<&'e Entry>> {
        let pins = pins(self.read::<Lock>()?.iter().flat_map(Lock::digests))?;
        let (mut text, mut added) = (self.text.clone(), Vec::new());
        for entry in entries {
            if let Added::Now(more) = spec::add(&text, entry.module())? {
                text = more;
                added.push(*entry);
            }
        }
        validate_languages(self, &pins, &text.parse()?, entries)?;
        self.rewrite(text)?;
        Ok(added)
    }

    /// Has its spec name, wherever it names one of `addresses`, the address that one is mapped to: each is looked
    /// for as the spec writes it.
    ///
    /// # Errors
    ///
    /// When the spec does not read then, or cannot be written.
    pub fn replace(&mut self, addresses: &BTreeMap<String, String>) -> Result<()> {
        let literal = |text: &str| Literal(text).to_string();
        let text = addresses
            .iter()
            .fold(self.text.clone(), |text, (from, to)| text.replace(&literal(from), &literal(to)));
        text.parse::<Spec>()?;
        self.rewrite(text).map(drop)
    }
}

/// Read the record and the path to report when it no longer agrees with the code.
pub(crate) fn read_with_path<T: Stored>(root: &Path) -> Result<Option<(T, &'static str)>> {
    match database::read(root, T::FILE).context(DATABASE)? {
        Some(text) => Ok(Some((text.parse().context(DATABASE)?, DATABASE))),
        None => legacy::<T>(root),
    }
}

fn legacy<T: Stored>(root: &Path) -> Result<Option<(T, &'static str)>> {
    match fs::read_to_string(root.join(T::FILE)) {
        Ok(text) => Ok(Some((text.parse()?, T::FILE))),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error).context(T::FILE),
    }
}

fn validate_languages(arch: &Arch, pins: &PinMap, spec: &Spec, entries: &[&Entry]) -> Result<()> {
    for entry in entries.iter().filter(|entry| matches!(entry.kind, Kind::Language(_))) {
        let others = spec.languages().iter().filter(|other| other.as_str() != entry.url);
        for other in others.map(Address::as_str) {
            let language = definition(module(arch, pins, other)?, other)?;
            ensure!(language.name != entry.name, "arch.spec has `{}` already: {other}", entry.name);
        }
    }
    Ok(())
}

/// The bytes of the module its spec names at `location`, which `pins` pins where it is at an
/// address.
///
/// # Errors
///
/// When it is not pinned, cannot be had, or is not what it must be.
pub(crate) fn module(arch: &Arch, pins: &PinMap, location: &str) -> Result<Vec<u8>> {
    pins.pin(Location::from(location))?.load(&arch.root.directory, &arch.cache)
}

/// What the modules a spec names at an address must be, as `digests` of its lock say.
///
/// # Errors
///
/// When one of them is no address, or no SHA-256.
pub(crate) fn pins<'a>(
    digests: impl IntoIterator<Item = (&'a String, &'a Sha256)>,
) -> Result<PinMap> {
    let pin = |(url, digest): (&String, &Sha256)| Ok((url.parse()?, *digest));
    digests.into_iter().map(pin).collect()
}

/// The language whose definition is `bytes`, which a spec names at `location`.
///
/// # Errors
///
/// When they are no definition.
pub(crate) fn definition(bytes: Vec<u8>, location: &str) -> Result<Definition> {
    String::from_utf8(bytes)?.parse().with_context(|| location.to_owned())
}

/// That there is no lock of a spec's very text, and why: checking it waits for `linter lock`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoLock {
    /// There is no stored lock.
    Missing,
    /// The lock is of another text: the spec changed since.
    Changed,
}

/// What who asks is told, with what to do.
impl Display for NoLock {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        f.write_str(match self {
            Self::Missing => "there is no architecture lock: run `linter lock`",
            Self::Changed => {
                "arch.spec changed since it was locked: run `linter lock` if it is meant"
            }
        })
    }
}

/// It stops a check.
impl Error for NoLock {}

/// Writes `text` as the file `name` of the repository at `root`, making the directory it is in first.
fn write(root: &Path, name: &str, text: &str) -> Result<()> {
    let path = root.join(name);
    path.parent().map_or(Ok(()), fs::create_dir_all)?;
    fs::write(path, text).with_context(|| name.to_owned())
}

/// What holds in any repository, whatever its layers are: a rule, and the line that checks it.
const RULES: [(&str, &str); 2] = [("cycles", "cycles \"files\""), ("versions", "versions")];

/// What a person does next, as comments below what holds already.
const STEPS: &str = "\
// Layers come next, after `linter add uses`: the most generic first, and each says what it may use.
//
//     layer \"packages\" \"packages/*\" { uses }
//     layer \"apps\" \"apps/*\" { uses \"packages\" }
//
// `linter catalog` lists what else can be held, and `linter add <name>` takes it in. `linter lock` after a change.
//
// What is wrong today need not be mended first: once the layers are there, `linter accept` keeps it as known, and
// checks tell what is new from then on. That is for a person to decide.
";

/// The text of a spec to begin with, where Git lists `files`: the languages of `catalog` they are in, the rules that
/// hold in any repository with their checks, and what a person does next.
fn beginning(files: &[source::Entry], catalog: &Catalog) -> Result<String> {
    let files: Vec<&str> = files.iter().filter_map(source::Entry::file).collect();
    let spoken = |entry: &&Entry| match &entry.kind {
        Kind::Language(definition) => files.iter().any(|file| definition.reads(file)),
        Kind::Rule { .. } => false,
    };
    let languages = catalog.entries.iter().filter(spoken);
    let languages: Vec<String> = languages.map(|entry| entry.module().to_string()).collect();
    ensure!(!languages.is_empty(), "no file here is in a language of {}", catalog.version);
    let rule = |(name, _): &(&str, &str)| catalog.get(name).map(|entry| entry.module().to_string());
    let rules = RULES.iter().map(rule).collect::<Result<Vec<_>>>()?;
    let checks = RULES.map(|(_, check)| check).join("\n");
    let (languages, rules) = (languages.join("\n"), rules.join("\n"));
    Ok(format!("{languages}\n\n{rules}\n\n{checks}\n\n{STEPS}"))
}
