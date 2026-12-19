//! The modules of one family of languages, by name.

use std::collections::HashMap;

use lang::definition::{ModuleSystem, modules::Home};
use relative_path::RelativePathBuf;

use super::Place;

use crate::FileId;

/// The files of one family of languages by the module they are.
#[derive(Default)]
pub(crate) struct ModuleMap {
    /// A module may be several files: some languages have one be all of a directory.
    files: HashMap<String, Vec<FileId>>,
}

impl ModuleMap {
    pub(crate) fn insert(&mut self, module: String, file: FileId) {
        self.files.entry(module).or_default().push(file);
    }

    /// The files of `module`.
    pub(crate) fn get(&self, module: &str) -> &[FileId] {
        self.files.get(module).map_or(&[], Vec::as_slice)
    }

    /// The module of the longest start of `parts` under `base`, at least `least` of them.
    pub(crate) fn longest(&self, base: &str, parts: &[String], least: usize) -> Option<Place<'_>> {
        (least..=parts.len()).rev().find_map(|used| {
            let module: RelativePathBuf =
                [base].into_iter().chain(parts[..used].iter().map(String::as_str)).collect();
            let files = self.files.get(module.as_str())?.as_slice();
            Some(Place { files: files.into(), rest: parts[used..].to_vec() })
        })
    }

    /// What is at `parts` under `base`, then `rest` inside it.
    pub(crate) fn under(
        &self,
        system: &ModuleSystem,
        base: &str,
        parts: &[String],
        rest: &[String],
    ) -> Option<Place<'_>> {
        let all: Vec<String> = parts.iter().chain(rest).cloned().collect();
        if system.home == Home::Module {
            // `base` may be a module written inside a file: that file is above it.
            let base = base.split('/').filter(|part| !part.is_empty()).map(str::to_owned);
            return self.longest("", &base.chain(all).collect::<Vec<_>>(), 1);
        }
        if system.home == Home::Namespace {
            return self.longest(base, &all, 1);
        }
        if system.submodules {
            return self.longest(base, &all, parts.len());
        }
        let files = self.exact(system, base, parts)?;
        Some(Place { files: files.into(), rest: rest.to_vec() })
    }

    /// The files of the module at `parts` under `base`, all of them.
    pub(crate) fn exact(
        &self,
        system: &ModuleSystem,
        base: &str,
        parts: &[String],
    ) -> Option<&[FileId]> {
        let exact = |parts: &[String]| self.indexed(system, base, parts);
        exact(parts).or_else(|| {
            // `./wallet.js` is the module `./wallet`.
            let (last, outer) = parts.split_last()?;
            let stem =
                system.endings.iter().find_map(|ending| last.strip_suffix(ending.as_str()))?;
            exact(&[outer, &[stem.to_owned()]].concat())
        })
    }

    /// The files of the module at `parts` under `base`: by its name, or as the index file that
    /// stands for its directory. `../index` is the module `..`, when that is no file beside the
    /// directory too.
    fn indexed(&self, system: &ModuleSystem, base: &str, parts: &[String]) -> Option<&[FileId]> {
        let module = |parts: &[String]| -> RelativePathBuf {
            [base].into_iter().chain(parts.iter().map(String::as_str)).collect()
        };
        let files = Some(self.get(module(parts).as_str())).filter(|it| !it.is_empty());
        files.or_else(|| {
            let (last, outer) = parts.split_last()?;
            let inner = self.get(module(outer).as_str());
            (system.index.contains(last) && inner.len() == 1).then_some(inner)
        })
    }
}
