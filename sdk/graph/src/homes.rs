//! Which module each file is, and what packages have for others by names of their own.

use std::collections::{HashMap, HashSet};

use lang::{Language, Names};

use crate::{
    Graph, Package,
    aliases::Aliases,
    module::{Modules, along, aside, module},
    pattern::fits,
    scopes::Site,
};

/// The files by the modules they are, and the packages they are in.
pub(crate) struct Homes<'a> {
    graph: &'a Graph,
    pub(crate) packages: &'a [Package],
    /// By family of languages, as `modules`.
    aliases: &'a HashMap<&'a str, Aliases>,
    modules: HashMap<&'a str, Modules>,
    /// The module each file is.
    of_files: Vec<String>,
}

/// Adds the files of `graph` to `modules` that only say what is in another, where that is not there.
fn asides<'a>(graph: &'a Graph, modules: &mut HashMap<&'a str, Modules>) {
    for (at, file) in graph.files.iter().enumerate() {
        let Some(language) = &file.language else { continue };
        let Some(home) = aside(language, &file.path) else { continue };
        let modules = modules.entry(language.family()).or_default();
        if modules.get(&home).is_empty() {
            modules.insert(home, at as u32);
        }
    }
}

impl<'a> Homes<'a> {
    pub(crate) fn new(
        graph: &'a Graph,
        names: &'a [Names],
        packages: &'a [Package],
        aliases: &'a HashMap<&'a str, Aliases>,
    ) -> Self {
        let mut modules: HashMap<&str, Modules> = HashMap::new();
        let mut homes = Vec::with_capacity(graph.files.len());
        for (at, file) in graph.files.iter().enumerate() {
            let home = file.language.as_ref().map(|language| {
                let namespace = names[at].namespace.as_deref();
                let home = module(language.imports(), &file.path, namespace);
                modules.entry(language.family()).or_default().insert(home.clone(), at as u32);
                home
            });
            homes.push(home.unwrap_or_default());
        }
        asides(graph, &mut modules);
        Self { graph, packages, aliases, modules, of_files: homes }
    }

    /// The modules of `language`'s family.
    pub(crate) fn modules(&self, language: &Language) -> Option<&Modules> {
        self.modules.get(language.family())
    }

    /// The module `file` is.
    pub(crate) fn home(&self, file: u32) -> &str {
        &self.of_files[file as usize]
    }

    /// What `find` has where `text`, named at `site`, is by a name the project has for it.
    pub(crate) fn aliased<T: PartialEq>(
        &self,
        site: Site,
        text: &str,
        find: impl Fn(&str) -> Option<T>,
    ) -> Option<T> {
        self.aliases.get(site.language.family())?.find(&site.file.path, text, find)
    }

    /// The file at `path`, from the root.
    pub(crate) fn path(&self, path: &str) -> Option<u32> {
        let files = &self.graph.files;
        files.binary_search_by(|file| file.path.as_str().cmp(path)).ok().map(|at| at as u32)
    }

    /// The file `package` is entered by, or its manifest.
    pub(crate) fn entry(&self, package: &Package) -> Option<u32> {
        let modules = self.modules(&package.language)?;
        let roots = || package.manifest.roots.iter().find_map(|root| modules.get(root).first());
        let entry = match self.offered(package, "") {
            Some(files) => files.first().copied(),
            None => roots().copied(),
        };
        entry.or_else(|| self.path(&package.path))
    }

    /// The files `package` has by `name`, the one that says what is in it first: none when they are
    /// not here, or it has none by that; nothing when it does not say what it has.
    pub(crate) fn offered(&self, package: &Package, name: &str) -> Option<Vec<u32>> {
        let modules = self.modules(&package.language)?;
        let entries = &package.manifest.entries;
        let fitting = entries.iter().filter_map(|entry| Some((fits(&entry.name, name)?, entry)));
        // Of two names that say as much of the start, the longer says more.
        let best = fitting.max_by_key(|((length, _), entry)| (*length, entry.name.len()));
        let mut files = Vec::new();
        if let Some(((_, rest), best)) = best {
            let all = entries.iter().filter(|one| one.name == best.name && !one.path.is_empty());
            for entry in all {
                let path = along(package.directory(), &entry.path.replace('*', rest));
                let found = self.at(&package.language, modules, &path).unwrap_or_default();
                files.extend(found);
            }
        }
        let mut seen = HashSet::new();
        files.retain(|file| seen.insert(*file));
        // One that says what it has has nothing else.
        let closed = entries.iter().any(|one| one.path.is_empty());
        (closed || !files.is_empty()).then_some(files)
    }

    /// The files of the module at `path`, from the root: one by its own name, or without its ending.
    pub(crate) fn at<'m>(
        &self,
        language: &Language,
        modules: &'m Modules,
        path: &str,
    ) -> Option<&'m [u32]> {
        if let Some(at) = self.path(path) {
            let files = modules.get(self.home(at));
            let at = files.iter().position(|one| *one == at)?;
            return Some(&files[at..=at]);
        }
        let parts: Vec<String> = path.split('/').map(str::to_owned).collect();
        modules.exact(language.imports(), "", &parts)
    }
}
