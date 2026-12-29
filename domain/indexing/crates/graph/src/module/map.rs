//! The modules of one family of languages, by name.

use std::collections::HashMap;

use lang::{
    Language,
    definition::{ModuleSystem, modules::Home},
};
use relative_path::{RelativePath, RelativePathBuf};

use super::{Place, name};

use crate::{FileId, unit::Units};

/// The files of one family of languages by the module they are.
#[derive(Default)]
pub(crate) struct ModuleMap {
    /// A module may be several files: some languages have one be all of a directory.
    files: HashMap<String, Vec<FileId>>,
    /// A test sees the files of its declared package in this directory, including other tests.
    test_packages: HashMap<String, HashMap<String, Vec<FileId>>>,
    /// Keep the actual stem and ending for imports that distinguish files of one module.
    paths: HashMap<String, FileId>,
}

impl ModuleMap {
    pub(super) fn record(&mut self, module: &str, id: FileId, path: Option<&str>) {
        self.files.entry(module.to_owned()).or_default().push(id);
        if let Some(path) = path {
            self.record_path(path, id);
        }
    }

    pub(super) fn fallback(&mut self, id: FileId, language: &Language, path: &str) {
        self.record_path(path, id);
        let module = name::of(language, path, None);
        self.files.entry(module).or_insert_with(|| vec![id]);
    }

    pub(super) fn record_package(&mut self, module: &str, package: Option<&str>, file: FileId) {
        let Some(package) = package else { return };
        let packages = self.test_packages.entry(module.to_owned()).or_default();
        packages.entry(package.to_owned()).or_default().push(file);
    }

    /// Imports and production callers see the ordinary module. In a test build, the
    /// package clause separates internal tests from an external test package.
    pub(crate) fn siblings(&self, home: &str, units: Units, from: FileId) -> &[FileId] {
        if units.files[from.index()].test
            && let Some(packages) = self.test_packages.get(home)
        {
            return units
                .namespace(from)
                .and_then(|name| packages.get(name))
                .map_or(&[], Vec::as_slice);
        }
        self.get(home)
    }

    /// Implementations are recorded before the files describing them.
    fn record_path(&mut self, path: &str, id: FileId) {
        self.paths.entry(path.to_owned()).or_insert(id);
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
        let path: RelativePathBuf =
            [base].into_iter().chain(parts.iter().map(String::as_str)).collect();
        if system.extensions.endings.is_empty() {
            return self.files.get(path.as_str()).map(Vec::as_slice);
        }
        self.source(system, path.as_str()).map(std::slice::from_ref)
    }

    fn source(&self, system: &ModuleSystem, path: &str) -> Option<&FileId> {
        let extensions = &system.extensions;
        for ending in &extensions.endings {
            if let Some(stem) = path.strip_suffix(ending.as_str()) {
                return extensions
                    .sources
                    .get(ending)
                    .and_then(|sources| self.with_ending(stem, sources))
                    .or_else(|| self.paths.get(path));
            }
        }
        // An explicit index must name a real file. Only a directory import can
        // fall back to its index, after trying a sibling file of the same name.
        let implicit = extensions.implicit.as_ref().unwrap_or(&extensions.endings);
        let direct = |stem: &str| self.with_ending(stem, implicit);
        let index = || {
            system.index.iter().find_map(|name| {
                let stem = RelativePath::new(path).join(name);
                direct(stem.as_str())
            })
        };
        direct(path).or_else(index)
    }

    fn with_ending(&self, stem: &str, endings: &[String]) -> Option<&FileId> {
        let mut candidate = stem.to_owned();
        endings.iter().find_map(|ending| {
            candidate.truncate(stem.len());
            candidate.push_str(ending);
            self.paths.get(&candidate)
        })
    }
}
