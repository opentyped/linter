use std::slice;

use lang::Names;
use manifest::{Dependency, Package, Purpose, Source};
use rayon::iter::{IntoParallelIterator as _, ParallelIterator as _};
use source::{Code, Parsed};
use word::path::{join, within};

use crate::{
    File, Graph, Name, Reference,
    imported::from,
    index::Index,
    language::Naming,
    scope::{Lead, Site},
    source::Declaration,
    typed,
};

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
        let index = Index::new(graph.source(), &names, &packages.all, &packages.settings);
        let look = |file: u32| {
            (references(&index, file), typed::known(&index, file, &types[file as usize]))
        };
        let found: Vec<_> = (0..graph.files.len() as u32).into_par_iter().map(look).collect();
        for (at, (references, known)) in found.into_iter().enumerate() {
            let first = graph.references.len() as u32;
            graph.references.extend(references);
            graph.files[at].references = first..graph.references.len() as u32;
            known.write(&mut graph);
        }
        graph.packages = packages.all;
        graph.workspaces = packages.workspaces;
        graph
    }
}

/// Makes test code of the files that are modules others say are.
fn test(graph: &mut Graph, names: &[Names]) {
    let home = |(file, names): (&File, &Names)| {
        let language = file.language.as_ref()?;
        Some(language.module_name(&file.path, names.namespace.as_deref()))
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

/// What the file at `at` names: imports and paths, or a manifest's dependencies.
fn references(index: &Index, at: u32) -> Vec<Reference> {
    let file = &index.code.files.all[at as usize];
    if let Some(language) = &file.language {
        let site = Site::new(Declaration::of(&index.code, file.nodes.start), language);
        let find = |named| index.find(site, named);
        let names = &index.code.names[at as usize];
        let files = names
            .files
            .iter()
            .map(|(from, line, path)| beside_file(index, file, *from, *line, path));
        return names.named.iter().filter_map(find).chain(files).collect();
    }
    let package = index.packages.get_by_path(&file.path);
    package.map_or_else(Vec::new, |package| {
        let depends = |stated| depends(index, package, file.nodes.start, stated);
        let used = package.manifest.dependencies.iter();
        used.filter(|one| !matches!(one.purpose, Some(Purpose::Development | Purpose::Indirect)))
            .map(depends)
            .collect()
    })
}

/// What is at `path` from the directory of `file`, which names it.
fn beside_file(index: &Index, file: &File, from_node: u32, line: u32, path: &str) -> Reference {
    let at = index.imported().file_at(file, path);
    // One in no known language has no node.
    let lead = at.map_or(Lead::Unknown, |at| Lead::file(index.code.files, at));
    let name = from(&file.path, path);
    let reference = Reference::new(from_node, line, Name::imported(name), lead, index.code.files);
    Reference { test: index.code.files.nodes[from_node as usize].test, imported: true, ..reference }
}

fn depends(index: &Index, from: &Package, node: u32, stated: &Dependency) -> Reference {
    let here = |directory: &String| {
        let mut all = index.packages.of(&from.language);
        let package = all.find(|one| one.directory() == directory);
        package.and_then(|package| index.modules.entry(package))
    };
    let lead = match &stated.source {
        Source::Directory(directory) => {
            here(directory).map_or(Lead::Unknown, |file| Lead::file(index.code.files, file))
        }
        Source::Unknown
        | Source::Inherited(_)
        | Source::Project
        | Source::Together
        | Source::Registry
        | Source::Address(_) => Lead::External(stated.package.clone()),
    };
    // What code calls it, so that both say the same; a manifest's own name where it cannot be.
    let text = stated.called.as_ref().unwrap_or(&stated.package).clone();
    let reference = Reference::new(node, stated.line, Name::imported(text), lead, index.code.files);
    Reference { imported: true, ..reference }
}
