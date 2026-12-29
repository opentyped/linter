use std::{collections::HashSet, sync::Arc};

use graph::{DeclarationId, FileId, Graph, ParamType};
use spec::layer::Places;

use crate::{
    contract::code::{
        Declaration, Declared, Host, Kind, Name, Origin, Param, Piece, Reference, Resolution,
        Target, Usage,
    },
    repository::Repository,
};

/// What a rule may ask of the repository's code: its declarations, its pieces and its names,
/// with test code left out.
pub(crate) struct Code {
    repository: Arc<Repository>,
    places: Arc<Places>,
}

impl Code {
    /// That of `repository`, its files placed by `places`.
    pub(crate) fn new(repository: Arc<Repository>, places: Arc<Places>) -> Self {
        Self { repository, places }
    }

    /// What `reference`, in `file`, names.
    fn reference(&self, file: &graph::File, reference: &graph::Reference) -> Reference {
        let graph = &self.repository.graph;
        let language = file.language.as_deref();
        let name =
            |name: &graph::Name| Name { text: name.text.clone(), parts: name.cuts(language) };
        let origin = |origin: &graph::Origin| Origin {
            name: name(&origin.name),
            target: target(graph, &self.places, &origin.outside.clone().into()),
        };
        let declared = graph
            .defining_file(&reference.target)
            .map(|file| graph.files[file.index()].path.clone());
        Reference {
            path: file.path.clone(),
            line: reference.line.into(),
            name: name(&reference.name),
            origins: reference.target.origins().iter().map(origin).collect(),
            target: target(graph, &self.places, &reference.target),
            imported: reference.imported,
            declared,
        }
    }

    /// What `node` is, as rules are told.
    fn declaration(&self, node: &graph::Declaration) -> Declaration {
        let graph = &self.repository.graph;
        let around = graph.around(node).filter(|node| node.syntax.kind == graph::Kind::Module);
        let mut scope: Vec<String> = around.map(|node| node.syntax.name.clone()).collect();
        scope.reverse();
        let signature = &node.syntax.signature;
        let param = |(param, found): (&graph::Param, &ParamType)| Param {
            name: param.name.clone(),
            type_: param.written.as_ref().map(|written| written.text.clone()),
            of: match found {
                ParamType::Of(at) => Some(declared(graph, *at)),
                ParamType::Unknown | ParamType::Outside => None,
            },
            outside: *found == ParamType::Outside,
        };
        Declaration {
            id: node.id.into(),
            parent: node.syntax.parent.map(u32::from),
            kind: node.syntax.kind.into(),
            name: node.syntax.name.clone(),
            path: graph.path(node).to_owned(),
            line: node.syntax.lines.first.into(),
            lines: node.syntax.size(),
            public: node.syntax.is_public(),
            params: signature.params.iter().zip(&node.types.params).map(param).collect(),
            returns: signature.returns.clone(),
            makes: node.types.makes.map(|at| declared(graph, at)),
            of: signature.owner.clone(),
            owner: node.types.owner.map(u32::from),
            implements: signature.implements.clone(),
            receiver: node.types.receiver.as_ref().map(|to| self.resolution(to)),
            implemented: node.types.implemented.iter().map(|to| self.resolution(to)).collect(),
            attributes: node.syntax.attributes.clone(),
            scope,
        }
    }

    /// What a name a declaration says of itself resolves to, at `to`, as rules are told.
    fn resolution(&self, to: &graph::Target) -> Resolution {
        let graph = &self.repository.graph;
        let declared = to.declaration().map(|at| declared(graph, at));
        Resolution { target: target(graph, &self.places, to), declared }
    }
}

impl Host for Code {
    fn is_private(&mut self, declaration: u32) -> bool {
        self.repository
            .graph
            .declarations
            .get(declaration as usize)
            .is_some_and(|node| node.syntax.is_private())
    }

    fn function_uses(&mut self) -> Vec<Usage> {
        let graph = &self.repository.graph;
        let uncertain = graph::Unresolved::from(graph);
        let sites = graph.references.iter().filter(|site| !site.test && !site.imported);
        sites
            .filter_map(|site| {
                let id = site.target.declaration()?;
                let node = &graph.declarations[id.index()];
                let kind = node.syntax.kind;
                if !matches!(kind, graph::Kind::Function | graph::Kind::Method) {
                    return None;
                }
                Some(Usage {
                    called: site.called,
                    uncertain: uncertain
                        .may_name(&graph.files[node.file.index()], &node.syntax.name),
                    declaration: id.into(),
                    caller: site.from.into(),
                    path: graph.path(&graph.declarations[site.from.index()]).to_owned(),
                    line: site.line.into(),
                })
            })
            .collect()
    }

    fn declarations(&mut self, path: String) -> Vec<Declaration> {
        let graph = &self.repository.graph;
        let Some(file) = graph.file(&path) else { return Vec::new() };
        let nodes = graph.declarations_of(file).iter().filter(|node| !node.test);
        nodes.map(|node| self.declaration(node)).collect()
    }

    fn members(&mut self, declaration: u32) -> Vec<Declaration> {
        let graph = &self.repository.graph;
        let Some(node) = graph.declarations.get(declaration as usize) else { return Vec::new() };
        let nodes = graph.inside(node).into_iter().filter(|node| !node.test);
        nodes.map(|node| self.declaration(node)).collect()
    }

    fn pieces(&mut self, path: String) -> Vec<Piece> {
        let graph = &self.repository.graph;
        let Some(file) = graph.file(&path) else { return Vec::new() };
        // Test code goes; what is left is numbered again.
        let test = |piece: &graph::Piece| graph.declarations[piece.declaration.index()].test;
        let mut numbers = Vec::with_capacity(file.pieces.len());
        let mut kept = 0;
        for one in &file.pieces {
            numbers.push(kept);
            kept += u32::from(!test(one));
        }
        let left = file.pieces.iter().filter(|one| !test(one));
        left.map(|one| piece(one, &numbers)).collect()
    }

    fn references(&mut self, path: String) -> Vec<Reference> {
        let Some(file) = self.repository.graph.file(&path) else { return Vec::new() };
        self.repository.references(file).map(|site| self.reference(file, site)).collect()
    }

    fn tells(&mut self, path: String, kind: Kind) -> bool {
        let file = self.repository.graph.file(&path);
        // What has no language has no declarations.
        let language = file.and_then(|file| file.language.as_ref());
        language.is_none_or(|language| language.definition.tells(kind.into()))
    }

    fn is_spoken(&mut self, kind: Kind) -> bool {
        let word = graph::Kind::from(kind).into();
        self.repository.graph.languages.iter().any(|language| !language.definition.lacks(word))
    }
}

/// Where a name leads, as rules are told: of what several files write together, the first file
/// of `graph` in each innermost instance of a layer it is in by `places`, and the first in none.
fn target(graph: &Graph, places: &Places, target: &graph::Target) -> Target {
    let path = |file: &FileId| graph.files[file.index()].path.as_str();
    match target {
        graph::Target::Declaration { file, .. } | graph::Target::File { file, .. } => {
            Target::File(path(file).to_owned())
        }
        graph::Target::Several(files) => {
            let mut seen = HashSet::new();
            let innermost = |file: &FileId| Some(&places.get(path(file))?.last()?.path);
            let one_each = files.iter().filter(|file| seen.insert(innermost(file)));
            Target::Several(one_each.map(|file| path(file).to_owned()).collect())
        }
        graph::Target::External(name) => Target::External(name.clone()),
        graph::Target::Library(name) => Target::Library(name.clone()),
        graph::Target::Unknown => Target::Unknown,
    }
}

/// The node of `graph` at `at`, told from elsewhere.
fn declared(graph: &Graph, at: DeclarationId) -> Declared {
    let node = &graph.declarations[at.index()];
    Declared {
        kind: node.syntax.kind.into(),
        name: node.syntax.name.clone(),
        path: graph.path(node).to_owned(),
    }
}

/// The code `one` is, as rules are told: `numbers` are those of its file's pieces once test code
/// is gone.
fn piece(one: &graph::Piece, numbers: &[u32]) -> Piece {
    Piece {
        shape: one.shape.into(),
        parent: one.parent.map(|parent| numbers[parent as usize]),
        node: one.declaration.into(),
        line: one.lines.first.into(),
        last: one.lines.last.into(),
        attribute: one.attribute,
        text: one.text.clone(),
    }
}
