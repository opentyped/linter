//! The modules of one family of languages, by name.

use std::{borrow::Cow, collections::HashMap};

use lang::{Here, Imports};
use word::path::join;

use crate::source::Code;

/// The files of one family of languages by the module they are.
#[derive(Default)]
pub(crate) struct ModuleMap {
    /// A module may be several files: some languages have one be all of a directory.
    files: HashMap<String, Vec<u32>>,
}

/// Where a path leads: the files of one module, and the names left over inside them.
#[derive(Debug)]
pub(crate) struct Place<'a> {
    pub(crate) files: Cow<'a, [u32]>,
    pub(crate) rest: Vec<String>,
}

impl Place<'_> {
    /// Its file: `own`, when that is among them.
    pub(crate) fn file(&self, own: u32) -> u32 {
        if self.files.contains(&own) { own } else { self.files[0] }
    }

    /// The declaration of `code` its files have by the longest start of the names left over,
    /// what they export by another name undone.
    pub(crate) fn declared(&self, code: &Code) -> Option<u32> {
        self.files.iter().find_map(|file| {
            let rest = code.inside(*file, &self.rest);
            let names: Vec<&str> = rest.iter().map(String::as_str).collect();
            let mut used = (1..=names.len()).rev();
            used.find_map(|used| code.declarations.declared.get(*file, &names[..used]))
        })
    }
}

impl ModuleMap {
    pub(crate) fn insert(&mut self, module: String, file: u32) {
        self.files.entry(module).or_default().push(file);
    }

    /// The files of `module`.
    pub(crate) fn get(&self, module: &str) -> &[u32] {
        self.files.get(module).map_or(&[], Vec::as_slice)
    }

    /// The module of the longest start of `parts` under `base`, at least `least` of them.
    pub(crate) fn find(&self, base: &str, parts: &[String], least: usize) -> Option<Place<'_>> {
        (least..=parts.len()).rev().find_map(|used| {
            let files = self.files.get(&join(base, &parts[..used]))?.as_slice();
            Some(Place { files: files.into(), rest: parts[used..].to_vec() })
        })
    }

    /// What is at `parts` under `base`, then `rest` inside it.
    pub(crate) fn under(
        &self,
        imports: &Imports,
        base: &str,
        parts: &[String],
        rest: &[String],
    ) -> Option<Place<'_>> {
        let all: Vec<String> = parts.iter().chain(rest).cloned().collect();
        if imports.here == Here::Module {
            // `base` may be a module written inside a file: that file is above it.
            let base = base.split('/').filter(|part| !part.is_empty()).map(str::to_owned);
            return self.find("", &base.chain(all).collect::<Vec<_>>(), 1);
        }
        if imports.here == Here::Namespace {
            return self.find(base, &all, 1);
        }
        if imports.submodules {
            return self.find(base, &all, parts.len());
        }
        let files = self.exact(imports, base, parts)?;
        Some(Place { files: files.into(), rest: rest.to_vec() })
    }

    /// The files of the module at `parts` under `base`, all of them.
    pub(crate) fn exact(&self, imports: &Imports, base: &str, parts: &[String]) -> Option<&[u32]> {
        let exact = |parts: &[String]| self.indexed(imports, base, parts);
        exact(parts).or_else(|| {
            // `./wallet.js` is the module `./wallet`.
            let (last, outer) = parts.split_last()?;
            let stem =
                imports.endings.iter().find_map(|ending| last.strip_suffix(ending.as_str()))?;
            exact(&[outer, &[stem.to_owned()]].concat())
        })
    }

    /// The files of the module at `parts` under `base`: by its name, or as the index file that
    /// stands for its directory. `../index` is the module `..`, when that is no file beside the
    /// directory too.
    fn indexed(&self, imports: &Imports, base: &str, parts: &[String]) -> Option<&[u32]> {
        let files = Some(self.get(&join(base, parts))).filter(|it| !it.is_empty());
        files.or_else(|| {
            let (last, outer) = parts.split_last()?;
            let inner = self.get(&join(base, outer));
            (imports.index.contains(last) && inner.len() == 1).then_some(inner)
        })
    }
}
