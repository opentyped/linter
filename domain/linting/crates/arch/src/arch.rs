use std::{collections::BTreeMap, fs, io::Write as _, path::Path};

use anyhow::{Context as _, Result, ensure};
use download::Cache;
use error::Kind;
use hash::Sha256;
use lang::Definition;
use source::{Entries, Repository, Root};
use spec::{Added, Address, DigestMap, Literal, Lock, Module, Spec, Stored};
use wasm::module::{Location, PinMap};

use crate::{
    catalog::{Catalog, Entry, Kind as EntryKind},
    database::{self, DATABASE},
    errors::{NoLock, classify, directory_error, invalid_spec},
    upgrade::{OLD_SPEC, regular},
};

/// A repository's location and spec, with access to its lock and module cache.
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
        let directory = Root::resolve(directory)?;

        let root = Root { directory: directory.clone(), here: directory };
        Ok(Self { root, text, cache: cache.clone() })
    }

    /// That of the repository `directory` is in: the nearest above it, or itself, that has a `stopslop/stopslop.spec`.
    /// What its spec names is fetched into `cache`.
    ///
    /// # Errors
    ///
    /// When there is none.
    pub fn open(directory: &Path, cache: &Cache) -> Result<Self> {
        let none = || {
            Kind::NotFound
                .message(format!("No {} in this project.", Spec::FILE))
                .with_reason(crate::errors::MISSING_SPEC)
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
            check_legacy(directory)?;
            return Ok(None);
        };
        store::local::inspect(&root.directory.join("stopslop"))?;
        let text = root.text(Spec::FILE)?;
        Ok(Some(Self { root, text, cache: cache.clone() }))
    }

    /// Writes a spec to begin with in `directory`, in the languages of its files, from `catalog`, and locks it: the
    /// modules of the release as it was built with them, the others as they answer. Nothing is written when one of
    /// them does not, not even `stopslop/`.
    ///
    /// # Errors
    ///
    /// When there is one here or above, no file is in a language of `catalog`, or what it names cannot be had.
    pub fn init(directory: &Path, catalog: &Catalog, cache: &Cache) -> Result<Self> {
        let directory = Root::resolve(directory)?;
        ensure_new(&directory)?;
        let Entries { all, .. } = entries(&directory)?;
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
        database::load(&self.root.directory)
    }

    /// Replaces only the database record for `T`.
    ///
    /// # Errors
    ///
    /// When it cannot be written.
    pub fn save<T: Stored>(&self, file: &T) -> Result<()> {
        database::save(&self.root.directory, T::FILE, &file.to_string())
            .map_err(database::storage_error)
            .context(DATABASE)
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
        let spec = finished(&self.text)?;
        let mut digests = DigestMap::default();
        for url in spec.modules().map(Module::address) {
            let Ok(address) = url.parse::<download::Address>() else { continue };
            let digest = match known.get(url) {
                Some(digest) => digest,
                None => fetch(&self.cache, &address)?,
            };
            digests.keep(url, digest);
        }
        Ok(Lock::new(Sha256::of(self.text.as_bytes()), digests))
    }

    /// Writes `text` as its spec, when it is another; whether it was.
    ///
    /// # Errors
    ///
    /// When `stopslop.spec` cannot be written.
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
            if let Added::Now(more) = spec::add(&text, entry.module()).map_err(invalid_spec)? {
                text = more;
                added.push(*entry);
            }
        }
        let spec = text.parse::<Spec>().map_err(invalid_spec)?;
        let load = |url: &str| definition(module(self, &pins, url)?, url);
        validate_languages(spec.languages(), entries, load)?;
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
        text.parse::<Spec>().map_err(invalid_spec)?;
        self.rewrite(text).map(drop)
    }
}

/// Publish only the approved module pins and spec digest for a checkout without the database.
///
/// # Errors
/// If the spec changed or the lock file cannot be safely replaced.
pub fn export_lock(root: &Path, lock: &Lock) -> Result<()> {
    store::local::inspect(&root.join("stopslop"))?;
    regular(root, Lock::FILE)?;
    let path = root.join(Lock::FILE);
    let draft = path.with_added_extension("tmp");
    let failure = |e: std::io::Error| {
        classify(e.into(), Kind::Internal, "cannot export stopslop/stopslop.lock")
    };
    let mut file = fs::File::create_new(&draft).map_err(failure)?;
    let result = file
        .write_all(lock.to_string().as_bytes())
        .and_then(|()| file.sync_all())
        .map_err(failure)
        .and_then(|()| {
            let text = source::read_source(root, Spec::FILE)?;
            ensure!(text.is_some_and(|s| Sha256::of(&s) == lock.spec()), NoLock::Changed.failure());
            fs::rename(&draft, path).map_err(failure)
        });
    result.inspect_err(|_| drop(fs::remove_file(draft)))
}

/// Read a spec with every rule declared.
///
/// # Errors
/// Reports the first mistake at its line in stopslop.spec.
pub fn finished(text: &str) -> Result<Spec> {
    text.parse::<Spec>().and_then(Spec::finished).map_err(invalid_spec)
}

fn fetch(cache: &Cache, address: &download::Address) -> Result<Sha256> {
    let bytes = address.fetch().map_err(|e| {
        classify(e, Kind::Unavailable, "downloading a module named in stopslop.spec failed")
    })?;
    cache.keep(&bytes).map_err(|e| classify(e, Kind::Internal, "cannot write the module cache"))
}

fn check_legacy(directory: &Path) -> Result<()> {
    let old = Root::nearest(directory, |above| {
        above.join(OLD_SPEC).is_file()
            || above.join(store::local::LEGACY_SPEC).is_file()
            || above.join(store::local::LEGACY_DATABASE).is_file()
    })?
    .is_some();
    ensure!(
        !old,
        Kind::FailedPrecondition
            .message("Legacy project found. Run `stopslop upgrade` to move it to stopslop/")
    );
    Ok(())
}

fn ensure_new(directory: &Path) -> Result<()> {
    let has_spec = |above: &Path| above.join(Spec::FILE).exists();
    let Some(Root { directory: root, .. }) = Root::nearest(directory, has_spec)? else {
        return Ok(());
    };
    ensure!(
        root != directory,
        Kind::AlreadyExists.message(format!("there is an {} already", Spec::FILE))
    );
    let conflict = Kind::AlreadyExists.message(format!("there is an {} above", Spec::FILE));
    let location = format!("{conflict}, in {}", root.display());
    Err(anyhow::Error::new(conflict).context(location))
}

pub(crate) fn entries(directory: &Path) -> Result<Entries> {
    Repository::open(directory)
        .map_err(|e| {
            classify(e, Kind::FailedPrecondition, "open a Git working tree to lint its files")
        })?
        .entries(directory)
        .map_err(directory_error)
}

/// Check each requested language against the other definitions in the proposed spec.
fn validate_languages(
    languages: &[Address],
    entries: &[&Entry],
    load: impl Fn(&str) -> Result<Definition>,
) -> Result<()> {
    for entry in entries.iter().filter(|entry| matches!(entry.kind, EntryKind::Language(_))) {
        for other in languages.iter().map(Address::as_str).filter(|&url| url != entry.url) {
            ensure!(
                load(other)?.name != entry.name,
                Kind::AlreadyExists.message(format!("stopslop.spec has `{}` already", entry.name))
            );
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
    let pin = pins.pin(Location::from(location)).map_err(|e| {
        classify(e, Kind::FailedPrecondition, "module is not locked: run `stopslop lock`")
    })?;
    pin.load(&arch.root.directory, &arch.cache)
        .map_err(|e| classify(e, Kind::Unavailable, "cannot load a module named in stopslop.spec"))
}

/// What the modules a spec names at an address must be, as `digests` of its lock say.
///
/// # Errors
///
/// When one of them is no address, or no SHA-256.
pub(crate) fn pins<'a>(
    digests: impl IntoIterator<Item = (&'a String, &'a Sha256)>,
) -> Result<PinMap> {
    let pin = |(url, digest): (&String, &Sha256)| {
        Ok((
            url.parse().context(
                Kind::FailedPrecondition
                    .message("invalid module address in stopslop.lock: run `stopslop lock`"),
            )?,
            *digest,
        ))
    };
    digests.into_iter().map(pin).collect()
}

/// The language whose definition is `bytes`, which a spec names at `location`.
///
/// # Errors
///
/// When they are no definition.
pub(crate) fn definition(bytes: Vec<u8>, location: &str) -> Result<Definition> {
    let invalid = "invalid language definition named in stopslop.spec";
    let text = String::from_utf8(bytes).context(Kind::InvalidArgument.message(invalid))?;
    text.parse()
        .with_context(|| location.to_owned())
        .map_err(|e| classify(e, Kind::InvalidArgument, invalid))
}

/// Writes `text` as the file `name` of the repository at `root`, making the directory it is in first.
fn write(root: &Path, name: &str, text: &str) -> Result<()> {
    let path = root.join(name);
    path.parent()
        .map_or(Ok(()), fs::create_dir_all)
        .and_then(|()| fs::write(path, text))
        .map_err(|e| classify(e.into(), Kind::Internal, "cannot write stopslop.spec"))
}

/// What holds in any repository, whatever its layers are: a rule, and the line that checks it.
const RULES: [(&str, &str); 2] = [("cycles", "cycles \"files\""), ("versions", "versions")];

/// What a person does next, as comments below what holds already.
const STEPS: &str = "\
// Layers come next, after `stopslop add uses`: the most generic first, and each says what it may use.
//
//     layer \"packages\" \"packages/*\" { uses }
//     layer \"apps\" \"apps/*\" { uses \"packages\" }
//
// `stopslop catalog` lists what else can be held, and `stopslop add <name>` takes it in. `stopslop lock` after a change.
//
// Run `stopslop check` to see current findings. For a justified exception, name the rule and reason in
// a `stopslop:allow <rule> -- <why>` comment or use `except` in the check. Firm findings must be fixed.
";

/// The text of a spec to begin with, where Git lists `files`: the languages of `catalog` they are in, the rules that
/// hold in any repository with their checks, and what a person does next.
fn beginning(files: &[source::Entry], catalog: &Catalog) -> Result<String> {
    let files: Vec<&str> = files.iter().filter_map(source::Entry::file).collect();
    let spoken = |entry: &&Entry| match &entry.kind {
        EntryKind::Language(definition) => files.iter().any(|file| definition.reads(file)),
        EntryKind::Rule { .. } => false,
    };
    let languages = catalog.entries.iter().filter(spoken);
    let languages: Vec<String> = languages.map(|entry| entry.module().to_string()).collect();
    ensure!(
        !languages.is_empty(),
        Kind::FailedPrecondition
            .message(format!("no file here is in a language of {}", catalog.version))
    );
    let rule = |(name, _): &(&str, &str)| catalog.get(name).map(|entry| entry.module().to_string());
    let rules = RULES.iter().map(rule).collect::<Result<Vec<_>>>()?;
    let checks = RULES.map(|(_, check)| check).join("\n");
    let (languages, rules) = (languages.join("\n"), rules.join("\n"));
    Ok(format!("{languages}\n\n{rules}\n\n{checks}\n\n{STEPS}"))
}
