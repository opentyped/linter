use std::slice;

use lang::Names;
use rayon::iter::{IntoParallelIterator as _, ParallelIterator as _};
use source::{Code, Parsed};
use word::path::{join, within};

use crate::{File, Graph, index::Index, module::module, typed::Typing};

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
        let index = Index::new(&graph, &names, &packages.all, &packages.settings);
        let typing = Typing { index: &index };
        let look = |file: u32| (index.references(file), typing.known(file, &types[file as usize]));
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
