use std::{
    fs,
    path::Path,
    slice,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    thread,
};

use anyhow::{Context as _, Result, anyhow};
use tree_sitter::{Parser, WasmStore, wasmtime::Engine};

use crate::{
    File, Graph, Kind, Language, Manifest, Node, Span,
    extract::{Facts, extract},
    index::Index,
    manifest::Stated,
    module::{join, module, within},
    name::Names,
    package::Package,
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

/// The graph of the code under `root`.
///
/// # Errors
///
/// When a file cannot be read, or a package's manifest is not one.
pub fn scan(
    engine: &Engine,
    root: &Path,
    languages: &[Arc<Language>],
    paths: Paths,
) -> Result<Graph> {
    let tests = paths.tests;
    let (paths, ignored) = paths.all.into_iter().partition(|path| !(paths.ignore)(path));
    let paths: Vec<String> = paths;
    let packages = packages(root, &paths, languages)?;
    let mut graph = Graph { ignored, ..Graph::default() };
    let mut names = Vec::with_capacity(paths.len());
    let reader = || Reader::new(engine, root, languages, &packages, tests);
    for (file, facts) in parallel(&paths, reader, Reader::read)? {
        names.push(facts.names.after(graph.nodes.len() as u32));
        graph.push(File { syntax: facts.code, allows: facts.allows, ..file }, facts.nodes);
    }
    test(&mut graph, &names);
    graph.packages = known(&graph, &packages);
    let files: Vec<u32> = (0..graph.files.len() as u32).collect();
    let index = Index::new(&graph, &names, &packages);
    let references = parallel(&files, || Ok(&index), |index, file| Ok(index.references(*file)))?;
    for (file, references) in graph.files.iter_mut().zip(references) {
        let first = graph.references.len() as u32;
        graph.references.extend(references);
        file.references = first..graph.references.len() as u32;
    }
    Ok(graph)
}

fn packages(root: &Path, paths: &[String], languages: &[Arc<Language>]) -> Result<Vec<Package>> {
    let mut packages = Vec::new();
    for path in paths {
        let name = path.rsplit('/').next().unwrap_or_default();
        for language in languages {
            let Some(rules) =
                language.manifest.package.as_ref().filter(|rules| rules.manifest == name)
            else {
                continue;
            };
            let text = fs::read_to_string(root.join(path)).with_context(|| path.clone())?;
            packages.push(Package::read(language, rules, path, &text)?);
        }
    }
    let shared: Vec<(String, Vec<Stated>)> = packages
        .iter_mut()
        .filter(|package| !package.shared.is_empty())
        .map(|package| (package.directory.clone(), std::mem::take(&mut package.shared)))
        .collect();
    for package in &mut packages {
        let around = shared.iter().filter(|(directory, _)| within(directory, &package.directory));
        let nearest = around.max_by_key(|(directory, _)| directory.len());
        package.share(nearest.map_or(&[], |(_, shared)| shared));
    }
    Ok(packages)
}

/// Makes test code of the files that are modules others say are.
fn test(graph: &mut Graph, names: &[Names]) {
    let home = |(file, names): (&File, &Names)| {
        let imports = &file.language.as_ref()?.manifest.imports;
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

/// `packages`, as the graph tells them.
fn known(graph: &Graph, packages: &[Package]) -> Vec<Manifest> {
    let file = |package: &Package| {
        graph.files.binary_search_by(|file| file.path.cmp(&package.manifest)).ok()
    };
    let known = packages.iter().filter_map(|package| {
        let (language, called_so) = (Arc::clone(&package.language), package.called_so());
        Some(Manifest { file: file(package)? as u32, language, called_so })
    });
    known.collect()
}

/// Reads files, one at a time.
struct Reader<'a> {
    root: &'a Path,
    languages: &'a [Arc<Language>],
    packages: &'a [Package],
    tests: &'a (dyn Fn(&str) -> bool + Sync),
    parser: Parser,
}

impl<'a> Reader<'a> {
    fn new(
        engine: &Engine,
        root: &'a Path,
        languages: &'a [Arc<Language>],
        packages: &'a [Package],
        tests: &'a (dyn Fn(&str) -> bool + Sync),
    ) -> Result<Self> {
        let mut parser = Parser::new();
        parser.set_wasm_store(WasmStore::new(engine)?)?;
        Ok(Self { root, languages, packages, tests, parser })
    }

    fn read(&mut self, path: &String) -> Result<(File, Facts)> {
        let name = path.rsplit('/').next().unwrap_or_default();
        let (stem, extension) = name.rsplit_once('.').unwrap_or((name, ""));
        let mut dialects = self.languages.iter().map(|one| Some((one, one.dialect(extension)?)));
        let language = dialects.find_map(|found| found);
        let mut file = File { path: path.clone(), test: (self.tests)(path), ..File::default() };
        let Some((language, dialect)) = language else {
            // A manifest is a node too: its dependencies are named from it.
            let package = self.packages.iter().find(|package| package.manifest == *path);
            let node = package.map(|package| Node::new(Kind::File, &package.name, Span::default()));
            return Ok((file, Facts { nodes: node.into_iter().collect(), ..Facts::default() }));
        };
        if self.root.join(path).is_symlink() {
            // What it leads to is read where it is, or is not the repository's.
            let file = File { broken: true, ..file };
            return Ok((file, Facts::default()));
        }
        let bytes = fs::read(self.root.join(path)).with_context(|| path.clone())?;
        let text = String::from_utf8_lossy(&bytes);
        self.parser.set_language(&dialect.grammar)?;
        let tree = self.parser.parse(text.as_ref(), None).with_context(|| path.clone())?;
        let facts = extract((language.as_ref(), dialect), &tree, &text, stem);
        file.language = Some(Arc::clone(language));
        file.broken = facts.broken;
        Ok((file, facts))
    }
}

/// `work` on each of `items`, in their order, on every core; `start` is called once on each.
fn parallel<I: Sync, S, O: Send>(
    items: &[I],
    start: impl Fn() -> Result<S> + Sync,
    work: impl Fn(&mut S, &I) -> Result<O> + Sync,
) -> Result<Vec<O>> {
    let cores =
        thread::available_parallelism().map_or(1, usize::from).min(items.len().div_ceil(16)).max(1);
    let next = AtomicUsize::new(0);
    let run = || -> Result<Vec<(usize, O)>> {
        let (mut state, mut done) = (start()?, Vec::new());
        loop {
            let at = next.fetch_add(1, Ordering::Relaxed);
            let Some(item) = items.get(at) else { return Ok(done) };
            done.push((at, work(&mut state, item)?));
        }
    };
    let mut done = Vec::with_capacity(items.len());
    thread::scope(|scope| -> Result<()> {
        let threads: Vec<_> = (0..cores).map(|_| scope.spawn(run)).collect();
        for thread in threads {
            done.extend(thread.join().map_err(|_| anyhow!("a reader panicked"))??);
        }
        Ok(())
    })?;
    done.sort_unstable_by_key(|(at, _)| *at);
    Ok(done.into_iter().map(|(_, output)| output).collect())
}
