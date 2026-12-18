use std::{collections::HashSet, sync::Arc};

use graph::{Graph, Node, Syntax};

use crate::{
    bindings::opentyped::linter::code::{
        Declaration, Declared, Host, Kind, Name, Origin, Param, Piece, Reference, Target,
    },
    layout::Layout,
    repository::Repository,
};

/// What a rule may ask of the repository's code: its declarations, its pieces and its names,
/// with test code left out.
pub(crate) struct Code {
    repository: Arc<Repository>,
    layout: Arc<Layout>,
}

impl Code {
    /// That of `repository`, laid out in `layout`.
    pub(crate) fn new(repository: Arc<Repository>, layout: Arc<Layout>) -> Self {
        Self { repository, layout }
    }

    /// What `reference`, in the file at `path`, names.
    fn reference(&self, path: &str, reference: &graph::Reference) -> Reference {
        let graph = &self.repository.graph;
        let language = graph.file(path).and_then(|file| file.language.as_deref());
        let name =
            |name: &graph::Name| Name { text: name.text.clone(), parts: name.cuts(language) };
        let origin = |origin: &graph::Origin| Origin {
            name: name(&origin.name),
            target: target(graph, &self.layout, &origin.target),
        };
        let declared = reference.to.map(|to| graph.path(&graph.nodes[to as usize]).to_owned());
        Reference {
            path: path.to_owned(),
            line: reference.line,
            name: name(&reference.name),
            origins: reference.origins.iter().map(origin).collect(),
            target: target(graph, &self.layout, &reference.target),
            imported: reference.imported,
            declared,
        }
    }
}

impl Host for Code {
    fn declarations(&mut self, path: String) -> Vec<Declaration> {
        let graph = &self.repository.graph;
        let Some(file) = graph.file(&path) else { return Vec::new() };
        let nodes = graph.nodes_of(file).iter().filter(|node| !node.test);
        nodes.map(|node| declaration(graph, node)).collect()
    }

    fn members(&mut self, declaration: u32) -> Vec<Declaration> {
        let graph = &self.repository.graph;
        let Some(node) = graph.nodes.get(declaration as usize) else { return Vec::new() };
        let nodes = graph.inside(node).into_iter().filter(|node| !node.test);
        nodes.map(|node| self::declaration(graph, node)).collect()
    }

    fn pieces(&mut self, path: String) -> Vec<Piece> {
        let graph = &self.repository.graph;
        let Some(file) = graph.file(&path) else { return Vec::new() };
        // Test code goes; what is left is numbered again.
        let test = |syntax: &Syntax| graph.nodes[syntax.node as usize].test;
        let mut numbers = Vec::with_capacity(file.syntax.len());
        let mut kept = 0;
        for syntax in &file.syntax {
            numbers.push(kept);
            kept += u32::from(!test(syntax));
        }
        let left = file.syntax.iter().filter(|syntax| !test(syntax));
        left.map(|syntax| piece(syntax, &numbers)).collect()
    }

    fn references(&mut self, path: String) -> Vec<Reference> {
        let graph = &self.repository.graph;
        let Some(file) = graph.file(&path) else { return Vec::new() };
        let references = graph.references_of(file).iter().filter(|reference| !reference.test);
        references.map(|reference| self.reference(&path, reference)).collect()
    }

    fn tells(&mut self, path: String, kind: Kind) -> bool {
        let file = self.repository.graph.file(&path);
        // What has no language has no declarations.
        let language = file.and_then(|file| file.language.as_ref());
        language.is_none_or(|language| language.tells(kind.into()))
    }

    fn is_spoken(&mut self, kind: Kind) -> bool {
        let word = graph::Kind::from(kind).as_str();
        self.repository.graph.languages.iter().any(|language| !language.lacks(word))
    }
}

/// What `node` of `graph` is, as rules are told.
fn declaration(graph: &Graph, node: &Node) -> Declaration {
    let around = graph.around(node).filter(|node| node.kind == graph::Kind::Module);
    let mut scope: Vec<String> = around.map(|node| node.name.clone()).collect();
    scope.reverse();
    let signature = &node.signature;
    let param = |param: &graph::Param| Param {
        name: param.name.clone(),
        type_: param.kind.clone(),
        of: param.of.map(|at| declared(graph, at)),
        outside: param.outside,
    };
    Declaration {
        id: node.id,
        parent: node.parent,
        kind: node.kind.into(),
        name: node.name.clone(),
        path: graph.path(node).to_owned(),
        line: node.span.first,
        lines: node.span.lines(),
        public: node.public,
        params: signature.params.iter().map(param).collect(),
        returns: signature.kind.clone(),
        makes: signature.makes.map(|at| declared(graph, at)),
        of: signature.of.clone(),
        owner: signature.owner,
        implements: signature.implements.clone(),
        attributes: signature.attributes.clone(),
        scope,
    }
}

/// Where a name leads, as rules are told: of what several files write together, the first file
/// of `graph` in each innermost instance of a layer of `layout`, and the first in none.
fn target(graph: &Graph, layout: &Layout, target: &graph::Target) -> Target {
    let path = |file: &u32| graph.files[*file as usize].path.clone();
    match target {
        graph::Target::File(file) => Target::File(path(file)),
        graph::Target::Several(files) => {
            let mut seen = HashSet::new();
            let innermost = |file: &u32| layout.of(*file).last().map(|place| &place.instance);
            let one_each = files.iter().filter(|file| seen.insert(innermost(file)));
            Target::Several(one_each.map(path).collect())
        }
        graph::Target::External(name) => Target::External(name.clone()),
        graph::Target::Library(name) => Target::Library(name.clone()),
        graph::Target::Unknown => Target::Unknown,
    }
}

/// The node of `graph` at `at`, told from elsewhere.
fn declared(graph: &Graph, at: u32) -> Declared {
    let node = &graph.nodes[at as usize];
    Declared { kind: node.kind.into(), name: node.name.clone(), path: graph.path(node).to_owned() }
}

/// The code `syntax` is, as rules are told: `numbers` are those of its file's pieces once test
/// code is gone.
fn piece(syntax: &Syntax, numbers: &[u32]) -> Piece {
    Piece {
        shape: syntax.shape.into(),
        parent: syntax.parent.map(|parent| numbers[parent as usize]),
        node: syntax.node,
        line: syntax.span.first,
        last: syntax.span.last,
        attribute: syntax.attribute,
        text: syntax.text.clone(),
    }
}
