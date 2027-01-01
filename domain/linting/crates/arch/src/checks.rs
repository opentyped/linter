//! Reuse one successful automatic check while the project inputs match.
//! Explicit checks and rules allowed to run programs never consult this snapshot.
use crate::{
    Arch, Linter,
    arch::{definition, entries},
    linter::finish,
};
use anyhow::Result;
use host::{Report, Trust};
use source::{Entry, Revision, Root};
use std::{
    fs,
    io::ErrorKind,
    path::PathBuf,
    sync::{Mutex, PoisonError},
    time::{Duration, Instant},
};
use wasm::module::{Location, Pin};

/// Last successful program-free rule report for one UI server. Documents stay live.
#[derive(Default)]
pub struct Checks(Mutex<Option<Checked>>);

struct Checked {
    inputs: Inputs,
    report: Report,
    at: Instant,
}

impl Checked {
    fn current(&self, inputs: Option<&Inputs>) -> bool {
        self.at.elapsed() < Duration::from_mins(1) && inputs == Some(&self.inputs)
    }
}

impl Checks {
    /// Check the current lock, repository and document state. Requests that allow
    /// reuse may share a recent report if the project still matches byte for byte.
    ///
    /// # Errors
    /// Propagates lock and check failures. Unreadable inputs disable reuse.
    pub fn run(&self, arch: &Arch, reuse_cache: bool) -> Result<Report> {
        let linter = Linter::locked(arch)?;
        let mut last = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let before = Inputs::read(&linter);
        if reuse_cache && let Some(saved) = last.as_ref().filter(|v| v.current(before.as_ref())) {
            let report = saved.report.clone();
            drop(last);
            return finish(arch, report);
        }
        *last = None;
        let report = linter.rules(Trust::Nothing)?;
        if let Some(inputs) = before.filter(|inputs| Inputs::read(&linter).as_ref() == Some(inputs))
        {
            *last = Some(Checked { inputs, report: report.clone(), at: Instant::now() });
        }
        drop(last);
        finish(arch, report)
    }
}

#[derive(PartialEq, Eq)]
struct Inputs {
    root: PathBuf,
    spec: Revision,
    modules: Vec<Revision>,
    files: Vec<(String, Option<Revision>)>,
    untracked: Vec<Entry>,
}

impl Inputs {
    fn read(linter: &Linter<'_>) -> Option<Self> {
        let arch = linter.modules.arch;
        let root = &arch.root;
        let paths = entries(&root.directory).ok()?;
        let files =
            paths.all.into_iter().map(|entry| Self::file(root, entry)).collect::<Option<_>>()?;
        Some(Self {
            root: root.directory.clone(),
            spec: Revision::of(arch.text().as_bytes()),
            modules: Self::modules(linter).ok()?,
            files,
            untracked: paths.untracked,
        })
    }

    fn file(root: &Root, entry: Entry) -> Option<(String, Option<Revision>)> {
        let Entry::File(path) = entry else { return None };
        let digest = match fs::symlink_metadata(root.directory.join(&path)) {
            Err(e) if e.kind() == ErrorKind::NotFound => None,
            Ok(info) if info.is_file() => Some(Revision::of(&root.read(&path).ok()?)),
            _ => return None,
        };
        Some((path, digest))
    }

    fn modules(linter: &Linter<'_>) -> Result<Vec<Revision>> {
        let root = &linter.modules.arch.root.directory;
        let mut modules = Vec::new();
        for rule in linter.spec.rules().iter() {
            let pin = linter.modules.pin(rule.address().as_str())?;
            modules.push(match pin {
                Pin::Address { sha256, .. } => sha256,
                Pin::File { path, .. } => Revision::of(&fs::read(root.join(path))?),
            });
        }
        for language in linter.spec.languages() {
            modules.extend(Self::language(linter, language.as_str())?);
        }
        Ok(modules)
    }

    fn language(linter: &Linter<'_>, path: &str) -> Result<Vec<Revision>> {
        let bytes = linter.modules.load(path)?;
        let mut revisions = vec![Revision::of(&bytes)];
        let language = definition(bytes, path)?;
        for reader in language.readers() {
            if let Location::File(file) = Location::from(path).beside(reader) {
                revisions
                    .push(Revision::of(&fs::read(linter.modules.arch.root.directory.join(file))?));
            }
        }
        Ok(revisions)
    }
}
