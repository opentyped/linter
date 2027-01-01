//! Reuse verified grammars across reads of a project.
use std::{collections::BTreeMap, path::Path, sync::Arc};

use anyhow::{Context as _, Result};
use download::Cache;
use hash::Sha256;
use lang::Language;
use wasm::module::Location;
use wasm::runtime::{self, Engine};

use crate::{
    Code, Entry, Languages, Root, Selection,
    embedded::Embedded,
    languages::{self, Loader},
};

fn readers(entries: &[Entry], definitions: &[Embedded]) -> Result<Sha256> {
    let mut modules = Vec::new();
    for item in definitions {
        let definition = &item.definition;
        let Some(pack) = &definition.package else { continue };
        if pack.sha256.is_some() || !item.applies(entries) {
            continue;
        }
        if let Location::File(path) = item.location.beside(&pack.module) {
            let bytes = std::fs::read(&path)
                .with_context(|| path)
                .with_context(|| languages::reader_error(&definition.name))?;
            modules.push(bytes);
        }
    }
    // Discard snapshots that could contain declarations or text from linked files.
    let policy = std::iter::once(b"rooted-v1".as_slice());
    Ok(Sha256::of_parts(policy.chain(modules.iter().map(Vec::as_slice))))
}

/// One engine and the active grammars from the last successful read.
/// An embedded definition's path identifies its immutable grammar pins and query.
#[derive(Default)]
pub struct Builtins {
    runtime: Option<Engine>,
    grammars: BTreeMap<String, Arc<Language>>,
}

impl Builtins {
    /// Identify active package readers whose contents are not pinned in the definitions.
    ///
    /// # Errors
    /// When a definition is invalid or an active local reader cannot be read.
    pub fn reader_fingerprint(entries: &[Entry]) -> Result<Sha256> {
        readers(entries, Embedded::all()?)
    }

    /// Select the same first-party files as a full read, without loading grammars or packs.
    ///
    /// # Errors
    /// A built-in language definition could not be read.
    pub fn selection(entries: &[Entry], root: &Path) -> Result<Selection> {
        let marks = Embedded::selected(entries)?.flat_map(|item| &item.definition.installed);
        Ok(Selection::excluding_installations(entries, root, marks))
    }

    /// Read first-party files with the currently applicable built-in languages.
    /// Reselect languages and reload package readers on every call.
    ///
    /// # Errors
    /// If initialization or reading fails, return the error and keep the previous grammars for retry.
    pub fn read(&mut self, entries: &[Entry], root: &Root, cache: &Cache) -> Result<Code> {
        let engine = match &self.runtime {
            Some(engine) => engine,
            None => self.runtime.insert(runtime::start()?),
        };
        let loader = Loader { root, cache, runtime: engine };
        let mut languages = Languages::default();
        let mut active = BTreeMap::new();
        for item in Embedded::selected(entries)? {
            let path = item.location.to_string();
            let language = languages.activate(item, &loader, self.grammars.get(&path))?;
            active.insert(path, language);
        }
        let selection = Selection::written(entries, root, &languages);
        let code = Code::read(root, &languages, selection, &|_| false, engine)?;
        self.grammars = active;
        Ok(code)
    }
}

#[cfg(test)]
mod tests {
    use super::readers;
    use crate::Entry;
    use crate::embedded::Embedded;
    use anyhow::{Context as _, Result};
    use std::fs;
    use wasm::module::Location;

    #[test]
    fn active_reader_changes() -> Result<()> {
        let folder = std::env::temp_dir().join(format!("stopslop-readers-{}", std::process::id()));
        fs::create_dir_all(&folder)?;
        let module = folder.join("local.wasm");
        let path = folder.join("python.toml").display().to_string();
        let mut python = Embedded::new(
            Location::from(path.as_str()),
            include_str!("../../../languages/python.toml"),
        )?;
        python.definition.package.as_mut().context("missing Python pack")?.module =
            "local.wasm".into();
        let definitions = [python];
        let files = [Entry::File("a.py".into())];
        let other = [Entry::File("a.rs".into())];
        let unused = readers(&other, &definitions)?;
        fs::write(&module, b"one")?;
        let before = readers(&files, &definitions)?;
        fs::write(&module, b"two")?;
        assert_ne!(before, readers(&files, &definitions)?);
        assert_eq!(unused, readers(&other, &definitions)?);
        fs::remove_file(module)?;
        let cause = readers(&files, &definitions).err().context("removed reader was ignored")?;
        let failure = error::Error::from(cause);
        assert_eq!(failure.kind, error::Kind::FailedPrecondition);
        assert_eq!(failure.details.metadata["language"], "python");
        assert!(!failure.message.contains("local.wasm"));
        assert!(failure.find::<std::io::Error>().is_some());
        fs::remove_dir(folder)?;
        Ok(())
    }
}
