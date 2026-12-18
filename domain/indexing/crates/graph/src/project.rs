//! The project as a graph: its files, what each declares and names, and where each name leads,
//! made from the parsed code.

use std::{collections::HashMap, fs, path::Path, slice, sync::Arc};

use anyhow::{Context as _, Result};
use lang::{Language, Named, Names, Node, Part, Stand};
use manifest::{Dependency, Purpose, Settings, Source};
use rayon::iter::{IntoParallelIterator as _, IntoParallelRefIterator as _, ParallelIterator as _};
use source::{Code, Parsed};
use word::path::{along, join, parent, within};

use crate::{
    Name, Package, Reference, Target, Workspace,
    border::Borders,
    file::{File, Files},
    module::{self, Modules},
    package::Packages,
    resolve::{Resolution, Resolver, Site, locate, look},
    signature::Signatures,
    symbol::{Declaration, Id, ImportMap, PreludeMap, Table},
};

/// Every file, node and reference; those of one file are beside each other.
#[derive(Debug, Default)]
pub struct Graph {
    /// Sorted by path.
    pub files: Vec<File>,
    /// By file, then in source order.
    pub nodes: Vec<Node>,
    /// By file, then in source order.
    pub references: Vec<Reference>,
    /// The project's packages.
    pub packages: Vec<Package>,
    /// What is read of it, as the spec has them.
    pub languages: Vec<Arc<Language>>,
    /// What says which of them are worked on together.
    pub workspaces: Vec<Workspace>,
    /// The paths that were not looked at, but for what Git ignores.
    pub ignored: Vec<String>,
    /// What is written for a type outside of it, by the type.
    pub(crate) owned: HashMap<Id, Vec<Id>>,
}

impl Graph {
    /// The file at `path`.
    #[must_use]
    pub fn file(&self, path: &str) -> Option<&File> {
        let at = self.files.binary_search_by(|file| file.path.as_str().cmp(path)).ok()?;
        Some(&self.files[at])
    }

    /// What `file` declares, itself first.
    #[must_use]
    pub fn nodes_of(&self, file: &File) -> &[Node] {
        &self.nodes[file.nodes.start as usize..file.nodes.end as usize]
    }

    /// What `file` names.
    #[must_use]
    pub fn references_of(&self, file: &File) -> &[Reference] {
        &self.references[file.references.start as usize..file.references.end as usize]
    }

    /// Adds `file` and its `nodes`, whose ids start at 0: they follow the ones here.
    pub(crate) fn push(&mut self, mut file: File, nodes: Vec<Node>) {
        let (at, first) = (self.files.len() as u32, self.nodes.len() as u32);
        self.nodes.extend(nodes.into_iter().map(|node| Node {
            id: first + node.id,
            parent: node.parent.map(|parent| first + parent),
            file: at,
            test: file.test || node.test,
            ..node
        }));
        file.nodes = first..self.nodes.len() as u32;
        file.syntax.iter_mut().for_each(|syntax| syntax.node += first);
        self.files.push(file);
    }

    /// Writes what `signatures` say of the types of one file's declarations.
    fn sign(&mut self, signatures: Signatures) {
        let Signatures { types, mut owners, outside } = signatures;
        for (node, part, of) in types {
            let signature = &mut self.nodes[node.index()].signature;
            match part {
                Part::Param(param) => signature.params[param].of = Some(of.into()),
                Part::Returns => signature.makes = Some(of.into()),
            }
        }
        for (node, param) in outside {
            self.nodes[node.index()].signature.params[param].outside = true;
        }
        owners.sort_unstable();
        for (id, owner) in owners {
            let node = &mut self.nodes[id.index()];
            node.signature.owner = Some(owner.into());
            if node.parent != Some(owner.into()) {
                self.owned.entry(owner).or_default().push(id);
            }
        }
    }

    /// The package `file` is in: the nearest manifest of its language above it.
    #[must_use]
    pub fn package(&self, file: &File) -> Option<&Package> {
        let holds = |one: &&Package| {
            let speaks = file.language.as_ref().is_some_and(|language| one.speaks(language));
            one.path == file.path || speaks && one.holds(&file.path)
        };
        self.packages.iter().filter(holds).max_by_key(|one| one.directory().len())
    }

    /// The path of the file `node` is in.
    #[must_use]
    pub fn path(&self, node: &Node) -> &str {
        &self.files[node.file as usize].path
    }

    /// What is directly in `node`, and, of a type, what is written for it elsewhere: an `impl`
    /// and its methods, a method with a receiver.
    #[must_use]
    pub fn inside(&self, node: &Node) -> Vec<&Node> {
        let own = self.nodes_of(&self.files[node.file as usize]).iter();
        let own = own.filter(|inner| inner.parent == Some(node.id));
        let elsewhere = self.owned.get(&Id::of(node)).into_iter().flatten();
        own.chain(elsewhere.map(|at| &self.nodes[at.index()])).collect()
    }

    /// What `node` is in, innermost first.
    pub fn around<'a>(&'a self, node: &'a Node) -> impl Iterator<Item = &'a Node> {
        let outer = |node: &&Node| node.parent.map(|parent| &self.nodes[parent as usize]);
        std::iter::successors(outer(&node), outer)
    }

    /// What `each` makes of the text of every file of it that `wanted` says, all read at once from under `root`, as
    /// text even where it is not UTF-8.
    ///
    /// # Errors
    ///
    /// When one cannot be read: the first, the same one every time.
    pub(crate) fn texts<T: Send>(
        &self,
        root: &Path,
        wanted: impl Fn(&File) -> bool + Sync,
        each: impl Fn(&File, &str) -> Vec<T> + Sync,
    ) -> Result<Vec<T>> {
        let read = |file: &File| -> Result<Vec<T>> {
            if !wanted(file) {
                return Ok(Vec::new());
            }
            let text = fs::read(root.join(&file.path)).with_context(|| file.path.clone())?;
            Ok(each(file, &String::from_utf8_lossy(&text)))
        };
        let read: Vec<_> = self.files.par_iter().map(read).collect();
        let mut all = Vec::new();
        for made in read {
            all.extend(made?);
        }
        Ok(all)
    }
}

impl From<Code> for Graph {
    /// Finds out what each name in `code` is, on every core.
    fn from(code: Code) -> Self {
        let Code { files, packages, languages, ignored } = code;
        let mut graph = Self { languages, ignored, ..Self::default() };
        let (mut names, mut types) = (Vec::with_capacity(files.len()), Vec::new());
        for Parsed { path, language, test, extract } in files {
            let first = graph.nodes.len() as u32;
            names.push(extract.names.after(first));
            types.push(extract.types.after(first));
            let file = File { path, language, test, broken: extract.broken, ..File::default() };
            graph
                .push(File { syntax: extract.code, allows: extract.allows, ..file }, extract.nodes);
        }
        test(&mut graph, &names);
        let files = Files { all: &graph.files, nodes: &graph.nodes, names: &names };
        let resolver = resolver(files, &packages.all, &packages.settings);
        let look = |file: u32| {
            let found = found(&resolver, file);
            let signatures = Signatures::of(&resolver, file, &types[file as usize], &found);
            (references(&resolver, file, found), signatures)
        };
        let found: Vec<_> = (0..graph.files.len() as u32).into_par_iter().map(look).collect();
        for (at, (references, known)) in found.into_iter().enumerate() {
            let first = graph.references.len() as u32;
            graph.references.extend(references);
            graph.files[at].references = first..graph.references.len() as u32;
            graph.sign(known);
        }
        graph.packages = packages.all;
        graph.workspaces = packages.workspaces;
        graph
    }
}

/// Makes test code of the files that are modules others say are.
fn test(graph: &mut Graph, names: &[Names]) {
    let of = |(file, names): (&File, &Names)| {
        let language = file.language.as_ref()?;
        Some(module::name::of(language, &file.path, names.namespace.as_deref()))
    };
    let modules: Vec<Option<String>> = graph.files.iter().zip(names).map(of).collect();
    let mut tests = Vec::new();
    for (module, names) in modules.iter().zip(names) {
        let below = |name| Some(join(module.as_ref()?, slice::from_ref(name)));
        tests.extend(names.tests.iter().filter_map(below));
    }
    let is_test = |module: &Option<String>| {
        module.as_ref().is_some_and(|module| tests.iter().any(|test| within(test, module)))
    };
    for at in (0..modules.len()).filter(|at| is_test(&modules[*at])) {
        graph.files[at].test = true;
        let nodes = graph.files[at].nodes.clone();
        let nodes = &mut graph.nodes[nodes.start as usize..nodes.end as usize];
        for node in nodes {
            node.test = true;
        }
    }
}

/// What is known of `files`, whose packages are `all`, and which have `aliases` for their paths,
/// all of it made before a name is looked up.
fn resolver<'a>(
    files: Files<'a>,
    all: &'a [Package],
    aliases: &'a HashMap<String, Settings>,
) -> Resolver<'a> {
    let paths = files.all.iter().map(|file| (file.path.as_str(), file.language.as_deref()));
    let borders = Borders::new(all, paths);
    let (packages, modules) = (Packages::new(all, aliases), Modules::new(files));
    let nameless = |at, of| nameless(files, &modules, &packages, at, of);
    let imports = ImportMap::new(files, nameless);
    let prelude = PreludeMap::new(files, |at| packages.directory_of(&files.all[at as usize]));
    let table = Table::new(files, imports, prelude, |file| borders.bound(file));
    Resolver::new(files, table, modules, packages, borders)
}

/// The name the import `of` in the file at `at` of `files` gives where it gives what the file it
/// imports calls itself: the namespace of that file, as `modules` and `packages` find it.
fn nameless<'a>(
    files: Files<'a>,
    modules: &Modules,
    packages: &Packages,
    at: u32,
    of: usize,
) -> Option<&'a str> {
    let import = &files.names[at as usize].bindings[of];
    let language = files.all[at as usize].language.as_ref()?;
    let site = Site::new(Declaration::of(files, import.within.into()), language);
    let place = locate(modules, packages, site, &import.path, &[])?;
    files.names[place.files[0] as usize].namespace.as_deref()
}

/// What each name the file at `at` writes is, as `resolver` finds it; `None` where there is nothing
/// to say of it: a local variable.
fn found(resolver: &Resolver, at: u32) -> Vec<Option<Reference>> {
    let Some(language) = &resolver.files.all[at as usize].language else { return Vec::new() };
    let named = &resolver.files.names[at as usize].named;
    named.iter().map(|named| find(resolver, language, named)).collect()
}

/// What `named`, written in `language`, is; `None` when there is nothing to say of it.
fn find(resolver: &Resolver, language: &Language, named: &Named) -> Option<Reference> {
    let site = Site::named(Declaration::of(resolver.files, named.from.into()), language, named);
    let (mut name, lead) = look(resolver, site, &named.path)?;
    let lead = if named.stand == Stand::Given { Resolution::Target(Target::Unknown) } else { lead };
    if named.all {
        name.text = [&name.text, site.language.imports().member(), "*"].concat();
    }
    let lead = lead.told(resolver.files, &resolver.table.overloads);
    let from = &resolver.files.nodes[named.from as usize];
    let reference = Reference::new(from.id, named.line, name, lead, resolver.files);
    let (test, imported) = (from.test || named.test, named.space.is_none());
    Some(Reference { test, imported, ..reference })
}

/// What the file at `at` names: `found` of its imports and paths, and the files it names by
/// path, or a manifest's dependencies.
fn references(resolver: &Resolver, at: u32, found: Vec<Option<Reference>>) -> Vec<Reference> {
    let file = &resolver.files.all[at as usize];
    if file.language.is_none() {
        return dependencies(resolver, file);
    }
    let named = resolver.files.names[at as usize].files.iter();
    let files = named.map(|(from, line, path)| beside_file(resolver, file, *from, *line, path));
    found.into_iter().flatten().chain(files).collect()
}

/// What `file` names where it is a package's manifest: the dependencies that count.
fn dependencies(resolver: &Resolver, file: &File) -> Vec<Reference> {
    let package = resolver.packages.get_by_path(&file.path);
    package.map_or_else(Vec::new, |package| {
        let depends = |stated| depends(resolver, package, file.nodes.start, stated);
        let used = package.manifest.dependencies.iter();
        used.filter(|one| !matches!(one.purpose, Some(Purpose::Development | Purpose::Indirect)))
            .map(depends)
            .collect()
    })
}

/// What is at `path` from the directory of `file`, which names it.
fn beside_file(
    resolver: &Resolver,
    file: &File,
    from_node: u32,
    line: u32,
    path: &str,
) -> Reference {
    let files = resolver.files;
    let at = files.beside(file, path);
    // One in no known language has no node.
    let lead = at.map_or(Resolution::Target(Target::Unknown), |at| Resolution::file(files, at));
    let name = along(parent(&file.path), path);
    let reference = Reference::new(from_node, line, Name::imported(name), lead, files);
    Reference { test: files.nodes[from_node as usize].test, imported: true, ..reference }
}

fn depends(resolver: &Resolver, from: &Package, node: u32, stated: &Dependency) -> Reference {
    let files = resolver.files;
    let here = |directory: &String| {
        let mut all = resolver.packages.of(&from.language);
        let package = all.find(|one| one.directory() == directory);
        package.and_then(|package| resolver.modules.entry(package))
    };
    let lead = match &stated.source {
        Source::Directory(directory) => here(directory)
            .map_or(Resolution::Target(Target::Unknown), |file| Resolution::file(files, file)),
        Source::Unknown
        | Source::Inherited(_)
        | Source::Project
        | Source::Together
        | Source::Registry
        | Source::Address(_) => Resolution::Target(Target::External(stated.package.clone())),
    };
    // What code calls it, so that both say the same; a manifest's own name where it cannot be.
    let text = stated.called.as_ref().unwrap_or(&stated.package).clone();
    let reference = Reference::new(node, stated.line, Name::imported(text), lead, files);
    Reference { imported: true, ..reference }
}
