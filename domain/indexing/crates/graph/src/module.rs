//! The modules of the project: by family of languages and name, and the one each file is.

mod map;
pub(crate) mod name;
mod place;

use std::collections::{HashMap, HashSet};

use lang::Language;

use crate::{Package, file::Files};

pub(crate) use map::ModuleMap;
pub(crate) use place::Place;

/// Every module, by family of languages, and the module each file is.
pub(crate) struct Modules<'a> {
    files: Files<'a>,
    by_family: HashMap<&'a str, ModuleMap>,
    /// The module each file is.
    names: Vec<String>,
}

impl<'a> Modules<'a> {
    /// Those of `files`, whose names say the namespace each is in.
    pub(crate) fn new(files: Files<'a>) -> Self {
        let mut by_family: HashMap<&str, ModuleMap> = HashMap::new();
        let mut names = Vec::with_capacity(files.all.len());
        for (at, file) in files.all.iter().enumerate() {
            let module = file.language.as_ref().map(|language| {
                let namespace = files.names[at].namespace.as_deref();
                let module = name::of(language, &file.path, namespace);
                by_family
                    .entry(language.definition.family())
                    .or_default()
                    .insert(module.clone(), at as u32);
                module
            });
            names.push(module.unwrap_or_default());
        }
        // A file that only says what is in another is its module, where that is not there.
        for (at, file) in files.all.iter().enumerate() {
            let Some(language) = &file.language else { continue };
            let Some(module) = name::described(language, &file.path) else { continue };
            let tree = by_family.entry(language.definition.family()).or_default();
            if tree.get(&module).is_empty() {
                tree.insert(module, at as u32);
            }
        }
        Self { files, by_family, names }
    }

    /// The modules of `language`'s family.
    pub(crate) fn of(&self, language: &Language) -> Option<&ModuleMap> {
        self.by_family.get(language.definition.family())
    }

    /// The module `file` is.
    pub(crate) fn name(&self, file: u32) -> &str {
        &self.names[file as usize]
    }

    /// The file `package` is entered by, or its manifest.
    pub(crate) fn entry(&self, package: &Package) -> Option<u32> {
        let modules = self.of(&package.language)?;
        let roots =
            || package.manifest.layout.roots.iter().find_map(|root| modules.get(root).first());
        let entry = match self.offered(package, "") {
            Some(files) => files.first().copied(),
            None => roots().copied(),
        };
        entry.or_else(|| self.files.get_by_path(&package.path))
    }

    /// The files `package` has by `name`, the one that says what is in it first: none when they are
    /// not here, or it has none by that; nothing when it does not say what it has.
    pub(crate) fn offered(&self, package: &Package, name: &str) -> Option<Vec<u32>> {
        self.of(&package.language)?;
        let paths = package.offered(name);
        let found = paths.iter().filter_map(|path| self.at(&package.language, path));
        let mut files: Vec<u32> = found.flatten().copied().collect();
        let mut seen = HashSet::new();
        files.retain(|file| seen.insert(*file));
        (package.is_closed() || !files.is_empty()).then_some(files)
    }

    /// The files of the module at `path`, from the root: one by its own name, or without its ending.
    pub(crate) fn at(&self, language: &Language, path: &str) -> Option<&[u32]> {
        let modules = self.of(language)?;
        if let Some(at) = self.files.get_by_path(path) {
            let files = modules.get(self.name(at));
            let at = files.iter().position(|one| *one == at)?;
            return Some(&files[at..=at]);
        }
        let parts: Vec<String> = path.split('/').map(str::to_owned).collect();
        modules.exact(&language.definition.imports, "", &parts)
    }
}
