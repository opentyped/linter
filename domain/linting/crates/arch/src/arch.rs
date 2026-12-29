use std::{collections::BTreeMap, fs, path::Path};

use anyhow::{Context as _, Result, ensure};
use download::Cache;
use error::Kind;
use hash::Sha256;
use lang::Definition;
use source::{Entries, Languages, Repository, Root};
use spec::{Added, DigestMap, Lock, Spec, Stored};
use wasm::module::{Location, Pin, PinMap};

use crate::{
    catalog::{Catalog, Entry, Kind as EntryKind},
    database,
    errors::{NoLock, classify, directory_error, invalid_spec},
    files::{filesystem, metadata},
    pinning::{PinPolicy, pin, pinned, repin},
    publication::{Export, SpecWriter},
    upgrade::OLD_SPEC,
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
        // Only a missing marker permits a search higher in the tree.
        let marker = |above: &Path| {
            above.join("stopslop").is_symlink() || !matches!(metadata(above, Spec::FILE), Ok(None))
        };
        let Some(root) = Root::nearest(directory, marker)? else {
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
        let lock = arch.pin(&catalog.digests())?;
        fs::create_dir_all(arch.root.directory.join("stopslop")).map_err(filesystem)?;
        SpecWriter::acquire(&arch.root.directory)?.install(None, &arch.text, &lock, None)?;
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
    /// Reject mismatched pins, a changed spec or a failed write.
    pub fn save<T: Stored>(&self, file: &T) -> Result<()> {
        let writer = SpecWriter::acquire(&self.root.directory)?;
        if T::FILE == Lock::FILE {
            let lock = file.to_string().parse::<Lock>()?;
            pinned(&self.text, &lock)?;
            return writer.install(Some(&self.text), &self.text, &lock, None);
        }
        database::store(&self.root.directory, file, || Ok(()))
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

    /// Pin the current text, fetching only addresses missing from `known`.
    ///
    /// # Errors
    /// Reject incomplete specs and unavailable modules.
    pub fn pin(&self, known: &DigestMap) -> Result<Lock> {
        pin(&self.cache, &self.text, known)
    }

    /// Replace the spec without approving it. Return whether the text changed.
    ///
    /// # Errors
    /// Reject external edits and failed writes.
    pub fn rewrite(&mut self, text: String) -> Result<bool> {
        let changed = text != self.text;
        SpecWriter::acquire(&self.root.directory)?.rewrite(&self.text, &text)?;
        self.text = text;
        Ok(changed)
    }

    /// Add missing declarations from this catalog. Repeating the request adds nothing.
    /// Editing a spec does not approve or update its lock.
    ///
    /// # Errors
    ///
    /// Reject unknown names, conflicting definitions, invalid specs or failed writes.
    pub fn add<'c>(
        &mut self,
        catalog: &'c Catalog,
        names: &[impl AsRef<str>],
    ) -> Result<Vec<&'c Entry>> {
        let writer = SpecWriter::acquire(&self.root.directory)?;
        let prior = self.read::<Lock>()?;
        let (text, added, _) = additions(self, catalog, names, prior.as_ref())?;
        writer.rewrite(&self.text, &text)?;
        self.text = text;
        Ok(added)
    }

    /// Replace quoted module addresses without approving the result.
    ///
    /// # Errors
    /// Reject invalid specs and failed writes.
    pub fn replace(&mut self, addresses: &BTreeMap<String, String>) -> Result<()> {
        let (text, _) = spec::replace(&self.text, addresses).map_err(invalid_spec)?;
        self.rewrite(text).map(drop)
    }
}

fn additions<'c>(
    arch: &Arch,
    catalog: &'c Catalog,
    names: &[impl AsRef<str>],
    lock: Option<&Lock>,
) -> Result<(String, Vec<&'c Entry>, Spec)> {
    let pins = pins(lock.into_iter().flat_map(Lock::digests))?;
    let (mut text, mut added) = (arch.text.clone(), Vec::new());
    for name in names {
        let entry = catalog.get(name.as_ref())?;
        if let Added::Now(more) = spec::add(&text, entry.module()).map_err(invalid_spec)? {
            text = more;
            added.push(entry);
        }
    }
    let spec = text.parse::<Spec>().map_err(invalid_spec)?;
    if added.iter().any(|entry| matches!(entry.kind, EntryKind::Language(_))) {
        let load = |url: &str| definition(module(arch, &pins, url)?, url);
        catalog.validate_languages(spec.languages(), lock, load)?;
    }
    Ok((text, added, spec))
}

/// Lock the current spec, optionally refreshing all pins or exporting them for CI.
///
/// # Errors
/// If another writer changes the spec, preparation fails or storage refuses the update.
pub fn lock(arch: &Arch, policy: PinPolicy, export: bool) -> Result<()> {
    let writer = SpecWriter::acquire(&arch.root.directory)?;
    let lock = match policy {
        PinPolicy::Refresh => arch.pin(&DigestMap::default())?,
        PinPolicy::Preserve => repin(&arch.cache, arch.text(), arch.read::<Lock>()?.as_ref())?,
    };
    if export {
        writer.export(&lock, Export::Approve)
    } else {
        writer.install(Some(arch.text()), arch.text(), &lock, None)
    }
}

/// Replace the opened spec and preserve its pins for addresses still used.
///
/// # Errors
/// On a conflicting edit, unresolved module or write failure.
pub fn relock(arch: &Arch, text: &str) -> Result<()> {
    let writer = SpecWriter::acquire(&arch.root.directory)?;
    let lock = repin(&arch.cache, text, arch.read::<Lock>()?.as_ref())?;
    writer.install(Some(arch.text()), text, &lock, None)
}

/// Add declarations and refresh pins only when this project had approved the opened text.
///
/// # Errors
/// Reject conflicts, invalid settings, unreadable locks or failed writes.
pub fn extend<'c>(
    arch: &Arch,
    catalog: &'c Catalog,
    names: &[String],
) -> Result<(Vec<&'c Entry>, bool, Spec)> {
    let writer = SpecWriter::acquire(&arch.root.directory)?;
    let prior = arch.read::<Lock>()?;
    let previous = prior.as_ref().filter(|lock| lock.spec() == Sha256::of(arch.text().as_bytes()));
    let (text, entries, spec) = additions(arch, catalog, names, prior.as_ref())?;
    let approved = if let Some(lock) = previous {
        pinned(arch.text(), lock)?;
        let lock = repin(&arch.cache, &text, Some(lock))?;
        writer.install(Some(arch.text()), &text, &lock, None)?;
        true
    } else {
        writer.rewrite(arch.text(), &text)?;
        // Adding a declaration can restore an earlier, complete approval.
        prior.as_ref().is_some_and(|lock| pinned(&text, lock).is_ok())
    };
    Ok((entries, approved, spec))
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

/// Load local files directly. For a pinned URL, reuse byte-identical embedded TOML first.
///
/// # Errors
///
/// Reject missing pins, unreadable modules and digest mismatches.
pub(crate) fn module(arch: &Arch, pins: &PinMap, location: &str) -> Result<Vec<u8>> {
    let pin = pins.pin(Location::from(location)).map_err(|e| {
        classify(e, Kind::FailedPrecondition, "module is not locked: run `stopslop lock`")
    })?;
    if let Pin::Address { sha256, .. } = &pin
        && let Some(bytes) = Languages::embedded(*sha256)
    {
        return Ok(bytes.to_vec());
    }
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
