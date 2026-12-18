//! Where files are as modules: `src/models/wallet.rs` is the module `src/models/wallet`,
//! and `src/models/mod.rs` is `src/models`. A namespace `App\Models` is `App/Models`.

mod tree;

use std::collections::{HashMap, HashSet};

use lang::{Language, Names};

use crate::{Package, language::Naming, source::Files};

pub(crate) use tree::{ModuleMap, Place};

/// Every module, by family of languages, and the module each file is.
pub(crate) struct Modules<'a> {
    files: Files<'a>,
    by_family: HashMap<&'a str, ModuleMap>,
    /// The module each file is.
    homes: Vec<String>,
}

impl<'a> Modules<'a> {
    /// Those of `files`, whose names say the namespace each is in.
    pub(crate) fn new(files: Files<'a>, names: &'a [Names]) -> Self {
        let mut by_family: HashMap<&str, ModuleMap> = HashMap::new();
        let mut homes = Vec::with_capacity(files.all.len());
        for (at, file) in files.all.iter().enumerate() {
            let home = file.language.as_ref().map(|language| {
                let namespace = names[at].namespace.as_deref();
                let home = language.module_name(&file.path, namespace);
                by_family.entry(language.family()).or_default().insert(home.clone(), at as u32);
                home
            });
            homes.push(home.unwrap_or_default());
        }
        // A file that only says what is in another is its module, where that is not there.
        for (at, file) in files.all.iter().enumerate() {
            let Some(language) = &file.language else { continue };
            let Some(home) = language.described(&file.path) else { continue };
            let tree = by_family.entry(language.family()).or_default();
            if tree.get(&home).is_empty() {
                tree.insert(home, at as u32);
            }
        }
        Self { files, by_family, homes }
    }

    /// The modules of `language`'s family.
    pub(crate) fn of(&self, language: &Language) -> Option<&ModuleMap> {
        self.by_family.get(language.family())
    }

    /// The module `file` is.
    pub(crate) fn home(&self, file: u32) -> &str {
        &self.homes[file as usize]
    }

    /// The file `package` is entered by, or its manifest.
    pub(crate) fn entry(&self, package: &Package) -> Option<u32> {
        let modules = self.of(&package.language)?;
        let roots = || package.manifest.roots.iter().find_map(|root| modules.get(root).first());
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
            let files = modules.get(self.home(at));
            let at = files.iter().position(|one| *one == at)?;
            return Some(&files[at..=at]);
        }
        let parts: Vec<String> = path.split('/').map(str::to_owned).collect();
        modules.exact(language.imports(), "", &parts)
    }
}
