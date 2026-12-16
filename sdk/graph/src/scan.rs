use std::{
    cell::RefCell,
    collections::{HashMap, HashSet},
    fs,
    path::Path,
    slice,
    sync::Arc,
};

use anyhow::{Context as _, Error, Result};

use rayon::iter::{IntoParallelIterator as _, IntoParallelRefIterator as _, ParallelIterator as _};
use thread_local::ThreadLocal;

use lang::{Extract, Kind, Language, Names, Node, Parser, Span};

use crate::{
    Ecosystem, File, Graph, Package, Workspace,
    index::Index,
    installed,
    module::{join, module, within},
    settings::{Reader, Settings},
    settle::settle,
    typed::Typing,
};

/// Which files there are, and which are special.
pub struct Paths<'a> {
    /// Every one, from the root, sorted.
    pub all: Vec<String>,
    /// Not looked at, beside what Git ignores.
    pub ignore: &'a (dyn Fn(&str) -> bool + Sync),
    /// Test code as a whole.
    pub tests: &'a (dyn Fn(&str) -> bool + Sync),
}

/// The graph of the code under `root`, read on every core by a `parser` each.
///
/// # Errors
///
/// When a file cannot be read, a package's manifest is not one, or there is installed code
/// among the files.
pub fn scan(
    parser: &(dyn Fn() -> Result<Parser> + Sync),
    root: &Path,
    languages: &[Arc<Language>],
    ecosystems: &[Ecosystem],
    paths: Paths,
) -> Result<Graph> {
    let tests = paths.tests;
    let (paths, ignored) = paths.all.into_iter().partition(|path| !(paths.ignore)(path));
    let paths: Vec<String> = paths;
    installed::refuse(root, &paths, languages)?;
    let (packages, workspaces) = packages(root, &paths, ecosystems)?;
    let mut graph = Graph { ignored, ..Graph::default() };
    let (mut names, mut types) = (Vec::with_capacity(paths.len()), Vec::new());
    // A grammar takes longer to load than most files to read: each thread loads it once.
    let scanners = ThreadLocal::new();
    let scanner = || {
        let scanner = Scanner::new(parser()?, root, languages, &packages, tests);
        Ok::<_, Error>(RefCell::new(scanner))
    };
    let read = |path: &String| scanners.get_or_try(scanner)?.borrow_mut().read(path);
    let read: Vec<_> = paths.par_iter().map(read).collect();
    drop(scanners);
    // The first that fails is told of, and not whichever was read first.
    for read in read {
        let (file, extract) = read?;
        let first = graph.nodes.len() as u32;
        names.push(extract.names.after(first));
        types.push(extract.types.after(first));
        graph.push(File { syntax: extract.code, allows: extract.allows, ..file }, extract.nodes);
    }
    test(&mut graph, &names);
    let settings = settings(root, &paths, ecosystems, &packages)?;
    let index = Index::new(&graph, &names, &packages, &settings);
    let typing = Typing { index: &index };
    let look = |file: u32| (index.references(file), typing.known(file, &types[file as usize]));
    let found: Vec<_> = (0..graph.files.len() as u32).into_par_iter().map(look).collect();
    for (at, (references, known)) in found.into_iter().enumerate() {
        let first = graph.references.len() as u32;
        graph.references.extend(references);
        graph.files[at].references = first..graph.references.len() as u32;
        graph.learn(known);
    }
    graph.languages = languages.to_vec();
    graph.packages = packages;
    graph.workspaces = workspaces;
    Ok(graph)
}

/// What `paths` are called beside, by family of languages.
fn settings<'a>(
    root: &Path,
    paths: &[String],
    ecosystems: &'a [Ecosystem],
    packages: &[Package],
) -> Result<HashMap<&'a str, Settings>> {
    let read = |one: &'a Ecosystem| {
        let called = &one.language.packaging()?.aliases;
        let reader = Reader { packager: &one.packager, root, paths, packages };
        let read = Settings::read(&reader, called);
        Some(read.map(|read| (one.language.family(), read)))
    };
    ecosystems.iter().filter_map(read).collect()
}

/// What the manifests and workspace files among `paths` say, each filled in with the others.
fn packages(
    root: &Path,
    paths: &[String],
    ecosystems: &[Ecosystem],
) -> Result<(Vec<Package>, Vec<Workspace>)> {
    let (mut packages, mut workspaces) = (Vec::new(), Vec::new());
    // Languages that share files share the manifests too: each is one package.
    let mut families = HashSet::new();
    for ecosystem in ecosystems.iter().filter(|one| families.insert(one.language.family())) {
        let (more, roots) = ecosystem.read(root, paths)?;
        packages.extend(more);
        workspaces.extend(roots);
    }
    settle(&mut packages, &workspaces, ecosystems)?;
    Ok((packages, workspaces))
}

/// Makes test code of the files that are modules others say are.
fn test(graph: &mut Graph, names: &[Names]) {
    let home = |(file, names): (&File, &Names)| {
        let imports = file.language.as_ref()?.imports();
        Some(module(imports, &file.path, names.namespace.as_deref()))
    };
    let homes: Vec<Option<String>> = graph.files.iter().zip(names).map(home).collect();
    let mut tests = Vec::new();
    for (home, names) in homes.iter().zip(names) {
        let below = |name| Some(join(home.as_ref()?, slice::from_ref(name)));
        tests.extend(names.tests.iter().filter_map(below));
    }
    let is_test = |home: &Option<String>| {
        home.as_ref().is_some_and(|home| tests.iter().any(|test| within(test, home)))
    };
    for at in (0..homes.len()).filter(|at| is_test(&homes[*at])) {
        graph.files[at].test = true;
        let nodes = graph.files[at].nodes.clone();
        let nodes = &mut graph.nodes[nodes.start as usize..nodes.end as usize];
        for node in nodes {
            node.test = true;
        }
    }
}

/// Reads files, one at a time.
struct Scanner<'a> {
    root: &'a Path,
    languages: &'a [Arc<Language>],
    packages: &'a [Package],
    tests: &'a (dyn Fn(&str) -> bool + Sync),
    parser: Parser,
}

impl<'a> Scanner<'a> {
    const fn new(
        parser: Parser,
        root: &'a Path,
        languages: &'a [Arc<Language>],
        packages: &'a [Package],
        tests: &'a (dyn Fn(&str) -> bool + Sync),
    ) -> Self {
        Self { root, languages, packages, tests, parser }
    }

    fn read(&mut self, path: &String) -> Result<(File, Extract)> {
        let name = path.rsplit('/').next().unwrap_or_default();
        let extension = name.rsplit_once('.').map_or("", |(_, extension)| extension);
        let language = self.languages.iter().find(|language| language.speaks(extension));
        let mut file = File { path: path.clone(), test: (self.tests)(path), ..File::default() };
        let Some(language) = language else {
            // A manifest is a node too: its dependencies are named from it.
            let package = self.packages.iter().find(|package| package.path == *path);
            let node = package.map(|package| {
                Node::new(
                    Kind::File,
                    package.manifest.name.as_deref().unwrap_or_default(),
                    Span::default(),
                )
            });
            return Ok((file, Extract { nodes: node.into_iter().collect(), ..Extract::default() }));
        };
        if self.root.join(path).is_symlink() {
            // What it leads to is read where it is, or is not the repository's.
            let file = File { broken: Some(0), ..file };
            return Ok((file, Extract::default()));
        }
        let bytes = fs::read(self.root.join(path)).with_context(|| path.clone())?;
        let text = String::from_utf8_lossy(&bytes);
        let extract = self.parser.read(language, name, &text).with_context(|| path.clone())?;
        file.language = Some(Arc::clone(language));
        file.broken = extract.broken;
        Ok((file, extract))
    }
}
