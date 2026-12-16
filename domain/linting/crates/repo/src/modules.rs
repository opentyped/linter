//! What a spec names that is loaded: rules, languages with their grammars and packs, models.

use std::{fs, path::PathBuf, sync::Arc};

use anyhow::{Context as _, Result, bail, ensure};
use graph::{Ecosystem, Graph, Paths};
use host::engine;
use lang::{Definition, Language, Packaging, Parser};
use packager::Packager;
use spec::{Lock, Spec, Spoken};

use crate::cache::{Cache, digest, is_remote};

/// Where modules are had from: files below `root`, and what was downloaded.
pub(crate) struct Modules {
    pub(crate) root: PathBuf,
    pub(crate) cache: Cache,
}

impl Modules {
    /// The graph of `all`, the files of the repository, with the languages `spec` names as they are in
    /// `lock`.
    pub(crate) fn graph(&self, spec: &Spec, lock: &Lock, all: Vec<String>) -> Result<Graph> {
        let engine = engine()?;
        let (mut languages, mut ecosystems) = (Vec::<Arc<Language>>::new(), Vec::new());
        for Spoken { path, .. } in &spec.languages {
            let definition = self.manifest(path, lock)?;
            let name = &definition.name;
            let twice = languages.iter().any(|known| known.name() == name);
            ensure!(!twice, "arch.spec has `{name}` twice: {path} is another file of it");
            let grammar = |module: &str, sha: &str| self.beside(path, module, Some(sha));
            let language = Language::new(&engine, definition, grammar)?;
            if let Some(Packaging { module, sha256, .. }) = language.packaging() {
                let wasm = self.beside(path, module, sha256.as_deref())?;
                let packager = Packager::load(&engine, &wasm).with_context(|| module.clone())?;
                let language = Arc::clone(&language);
                ecosystems.push(Ecosystem { language, packager: Arc::new(packager) });
            }
            languages.push(language);
        }
        let one_of = |paths: &[spec::Paths], path: &str| paths.iter().any(|one| one.has(path));
        let ignore = |path: &str| one_of(&spec.ignore, path);
        let tests = |path: &str| one_of(&spec.tests, path);
        if let Some(inner) = all.iter().find(|path| path.ends_with('/') && !ignore(path)) {
            bail!(
                "{inner} is a Git repository of its own, so nothing was checked: have .gitignore \
                 leave it out, make it a submodule, or ignore it in arch.spec with a reason"
            );
        }
        let paths = Paths { all, ignore: &ignore, tests: &tests };
        graph::scan(&|| Parser::new(&engine), &self.root, &languages, &ecosystems, paths)
    }
    /// The bytes of `module`: a path from the root, or a URL as locked.
    pub(crate) fn module(&self, module: &str, lock: &Lock) -> Result<Vec<u8>> {
        if !is_remote(module) {
            return fs::read(self.root.join(module)).with_context(|| format!("reading {module}"));
        }
        let sha256 = lock.modules.get(module);
        self.cache.get(module, sha256.with_context(|| format!("{module} is not locked"))?)
    }

    pub(crate) fn manifest(&self, language: &str, lock: &Lock) -> Result<Definition> {
        let text = String::from_utf8(self.module(language, lock)?)?;
        Definition::parse(&text).with_context(|| language.to_owned())
    }

    pub(crate) fn described(&self, model: &str, lock: &Lock) -> Result<model::Definition> {
        let text = String::from_utf8(self.module(model, lock)?)?;
        model::Definition::parse(&text).with_context(|| model.to_owned())
    }

    /// The bytes of `module`, which `language` names by its URL or its path from there. It has to
    /// be `sha256`, which only what is here can do without.
    fn beside(&self, language: &str, module: &str, sha256: Option<&str>) -> Result<Vec<u8>> {
        let beside = language.rsplit_once('/').map_or("", |(directory, _)| directory);
        let full = match beside {
            _ if is_remote(module) => module.to_owned(),
            "" => module.to_owned(),
            _ => format!("{beside}/{module}"),
        };
        if is_remote(&full) {
            let sha256 =
                sha256.with_context(|| format!("{language} gives no sha256 of {module}"))?;
            return self.cache.get(&full, sha256);
        }
        let bytes = fs::read(self.root.join(&full)).with_context(|| format!("reading {full}"))?;
        let found = digest(&bytes);
        let is = sha256.is_none_or(|sha256| sha256 == found);
        ensure!(is, "{full} is not {}, but {found}", sha256.unwrap_or_default());
        Ok(bytes)
    }
}
