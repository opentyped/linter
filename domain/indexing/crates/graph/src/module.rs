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
        let mut modules =
            Self { by_family: HashMap::new(), names: Vec::with_capacity(files.len()) };
        for (index, (file, spaces)) in (0..).zip(files.iter().zip(namespaces)) {
            let package = spaces.last().map(String::as_str);
            let name = modules.register(FileId::from(index), file, package);
            modules.names.push(name);
        }
        modules.declarations(files);
        modules
    }

    fn register(&mut self, id: FileId, file: &File, package: Option<&str>) -> Option<String> {
        let language = file.language.as_deref()?;
        let family = language.definition.family().to_owned();
        let tree = self.by_family.entry(family).or_default();
        let module = name::of(language, &file.path, package);
        let system = &language.definition.modules;
        if system.has_directory_modules() {
            tree.record_package(&module, package, id);
            if file.test {
                return Some(module);
            }
        }
        let path = (!system.extensions.endings.is_empty()).then_some(file.path.as_str());
        tree.record(&module, id, path);
        Some(module)
    }

    /// A declaration file only supplies module paths that have no implementation.
    fn declarations(&mut self, files: &[File]) {
        for (index, file) in (0..).zip(files) {
            let Some(language) = &file.language else { continue };
            let Some(path) = name::described(language, &file.path) else { continue };
            let family = language.definition.family().to_owned();
            let tree = self.by_family.entry(family).or_default();
            tree.fallback(FileId::from(index), language, &path);
        }
    }

    /// A test module includes its descendants in the declaring language family only.
    pub(crate) fn tests(&self, files: &[File], tests: &[Vec<String>]) -> Vec<FileId> {
        let mut roots = HashMap::new();
        for (at, names) in tests.iter().enumerate().filter(|(_, names)| !names.is_empty()) {
            let Some(language) = &files[at].language else { continue };
            let module = RelativePath::new(self.name(FileId::from(at as u32)));
            let family = roots.entry(language.definition.family()).or_insert_with(HashSet::new);
            family.extend(names.iter().map(|name| module.join(name)));
        }
        let tested = |(at, file): (u32, &File)| {
            let family = file.language.as_ref()?.definition.family();
            let paths = roots.get(family)?;
            let id = FileId::from(at);
            let mut parents = RelativePath::new(self.name(id)).ancestors();
            parents.any(|path| paths.contains(path)).then_some(id)
        };
        (0..).zip(files).filter_map(tested).collect()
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
