//! The modules of the project: by family of languages and name, and the one each file is.

mod map;
mod name;
mod place;

use std::collections::{HashMap, HashSet};

use lang::Language;
use relative_path::RelativePath;

use crate::{File, FileId, Package, unit::Units};

pub(crate) use map::ModuleMap;
pub(crate) use place::Place;

/// Every module, by family of languages, and the module each file is.
pub(crate) struct Modules {
    by_family: HashMap<String, ModuleMap>,
    /// The module each file is; none where it is in no language.
    names: Vec<Option<String>>,
}

impl Modules {
    /// Those of `files`, each in the `namespaces` it says, the outermost first.
    pub(crate) fn new(files: &[File], namespaces: &[Vec<String>]) -> Self {
        let mut by_family: HashMap<String, ModuleMap> = HashMap::new();
        let mut names = Vec::with_capacity(files.len());
        for (at, (file, spaces)) in files.iter().zip(namespaces).enumerate() {
            names.push(file.language.as_ref().map(|language| {
                let module = name::of(language, &file.path, spaces.last().map(String::as_str));
                let family = by_family.entry(language.definition.family().to_owned());
                let tree = family.or_default();
                let id = FileId::from(at as u32);
                let directory = language.definition.modules.has_directory_modules();
                if directory && let Some(package) = spaces.last() {
                    tree.record_package(&module, package, id);
                }
                if directory && file.test {
                    return module;
                }
                tree.insert(module.clone(), id);
                if !language.definition.modules.extensions.endings.is_empty() {
                    tree.record_path(&file.path, id);
                }
                module
            }));
        }
        // A file that only says what is in another is its module, where that is not there.
        for (at, file) in files.iter().enumerate() {
            let Some(language) = &file.language else { continue };
            let Some(path) = name::described(language, &file.path) else { continue };
            let tree = by_family.entry(language.definition.family().to_owned()).or_default();
            tree.record_path(&path, FileId::from(at as u32));
            let module = name::of(language, &path, None);
            if tree.get(&module).is_empty() {
                tree.insert(module, FileId::from(at as u32));
            }
        }
        Self { by_family, names }
    }

    /// The files that are test code: in a module that a file says is a test module below it, of
    /// those each says in `tests`.
    pub(crate) fn tests(&self, tests: &[Vec<String>]) -> impl Iterator<Item = FileId> + '_ {
        let mut said = Vec::new();
        for (module, tests) in self.names.iter().zip(tests) {
            let below = |name| Some(RelativePath::new(module.as_ref()?).join(name).into_string());
            said.extend(tests.iter().filter_map(below));
        }
        let is_test = move |module: &String| {
            said.iter().any(|test| RelativePath::new(module).starts_with(test))
        };
        let modules = (0..).zip(&self.names);
        modules
            .filter(move |(_, module)| module.as_ref().is_some_and(&is_test))
            .map(|(at, _)| FileId::from(at))
    }

    /// The modules of `language`'s family.
    pub(crate) fn of(&self, language: &Language) -> Option<&ModuleMap> {
        self.by_family.get(language.definition.family())
    }

    /// The module `file` is.
    pub(crate) fn name(&self, file: FileId) -> &str {
        self.names[file.index()].as_deref().unwrap_or_default()
    }

    /// The file of `units` that `package` is entered by, or its manifest.
    pub(crate) fn entry(&self, units: Units, package: &Package) -> Option<FileId> {
        let modules = self.of(&package.language)?;
        let roots =
            || package.manifest.layout.roots.iter().find_map(|root| modules.get(root).first());
        let entry = match self.exported(units, package, "") {
            Some(files) => files.first().copied(),
            None => roots().copied(),
        };
        entry.or_else(|| units.get_by_path(&package.path))
    }

    /// The files of `units` that `package` has by `name`, the one that says what is in it first:
    /// none when they are not here, or it has none by that; nothing when it does not say what it
    /// has.
    pub(crate) fn exported(
        &self,
        units: Units,
        package: &Package,
        name: &str,
    ) -> Option<Vec<FileId>> {
        self.of(&package.language)?;
        let paths = package.exported(name);
        let found = paths.iter().filter_map(|path| self.at(units, &package.language, path));
        let mut files: Vec<FileId> = found.flatten().copied().collect();
        let mut seen = HashSet::new();
        files.retain(|file| seen.insert(*file));
        (package.is_closed() || !files.is_empty()).then_some(files)
    }

    /// The files of `units` of the module at `path`, from the root: one by its own name, or
    /// without its ending.
    pub(crate) fn at(&self, units: Units, language: &Language, path: &str) -> Option<&[FileId]> {
        let modules = self.of(language)?;
        if let Some(at) = units.get_by_path(path) {
            let files = modules.get(self.name(at));
            let at = files.iter().position(|one| *one == at)?;
            return Some(&files[at..=at]);
        }
        let parts: Vec<String> = path.split('/').map(str::to_owned).collect();
        modules.exact(&language.definition.modules, "", &parts)
    }
}
