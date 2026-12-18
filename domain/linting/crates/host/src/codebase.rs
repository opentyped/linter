use std::{collections::HashSet, sync::Arc};

use graph::{DeclarationId, Graph, Node, ParamType};

use crate::{
    bindings::opentyped::linter::{
        code::{self, Declaration, Declared, Kind, Name, Origin, Param, Piece, Reference, Target},
        packages::{self, Dependency, Offer, Package},
    },
    layout::Layout,
    repository::Repository,
};

/// The code and manifests of the repository as rules may see them: test code is left out, and
/// needs that are only indirect.
#[derive(Clone)]
pub(crate) struct Codebase {
    pub(crate) repository: Arc<Repository>,
    pub(crate) layout: Arc<Layout>,
}

impl Codebase {
    /// That of `repository`.
    pub(crate) fn new(repository: Arc<Repository>) -> Self {
        Self { layout: Arc::new(Layout::new(Arc::clone(&repository))), repository }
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
        let declared = reference.to.map(|to| graph.path(&graph.nodes[to.index()]).to_owned());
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

impl code::Host for Codebase {
    fn declarations(&mut self, path: String) -> Vec<Declaration> {
        let graph = &self.repository.graph;
        let Some(file) = graph.file(&path) else { return Vec::new() };
        let nodes = graph.nodes_of(file).iter().filter(|node| !node.test);
        nodes.map(|node| describe(graph, node)).collect()
    }

    fn members(&mut self, declaration: u32) -> Vec<Declaration> {
        let graph = &self.repository.graph;
        let Some(node) = graph.nodes.get(declaration as usize) else { return Vec::new() };
        let nodes = graph.inside(node).into_iter().filter(|node| !node.test);
        nodes.map(|node| describe(graph, node)).collect()
    }

    fn pieces(&mut self, path: String) -> Vec<Piece> {
        let graph = &self.repository.graph;
        let Some(file) = graph.file(&path) else { return Vec::new() };
        // Test code goes; what is left is numbered again.
        let test = |piece: &graph::Piece| graph.nodes[piece.declaration.index()].test;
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
        let graph = &self.repository.graph;
        let Some(file) = graph.file(&path) else { return Vec::new() };
        let references = graph.references_of(file).iter().filter(|reference| !reference.test);
        references.map(|reference| self.reference(&path, reference)).collect()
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

impl packages::Host for Codebase {
    fn packaged(&mut self, path: String) -> Option<Package> {
        let graph = &self.repository.graph;
        let package = graph.package(graph.file(&path)?)?;
        Some(Package { manifest: package.path.clone(), called_so: package.calls_so() })
    }

    fn dependencies(&mut self, manifest: String) -> Vec<Dependency> {
        let package = package(&self.repository.graph, &manifest);
        let needs = package.into_iter().flat_map(|package| &package.manifest.dependencies);
        // What it does not need itself is there to be named, and for nothing to be said of.
        let needs = needs.filter(|one| one.purpose != Some(manifest::Purpose::Indirect));
        needs.map(Dependency::from).collect()
    }

    fn replacements(&mut self, path: String) -> Vec<Dependency> {
        let graph = &self.repository.graph;
        let packages = graph.packages.iter().filter(|package| package.path == path);
        let workspaces = graph.workspaces.iter().filter(|workspace| workspace.path == path);
        let own = packages.flat_map(|package| &package.manifest.replacements);
        let all = own.chain(workspaces.flat_map(|workspace| &workspace.says.replacements));
        all.map(|one| Dependency::from(&one.by)).collect()
    }

    fn offered(&mut self, manifest: String) -> Vec<(String, Offer)> {
        let graph = &self.repository.graph;
        let package = package(graph, &manifest);
        let inherited = package.into_iter().flat_map(|package| &package.inherits);
        let workspaces = inherited.map(|at| &graph.workspaces[*at]);
        let offers = |workspace: &graph::Workspace| {
            let offer = |offer: &manifest::Offer| {
                let what = Dependency::from(&offer.dependency);
                (workspace.path.clone(), Offer { name: offer.name.clone(), what })
            };
            workspace.says.offers.iter().map(offer).collect::<Vec<_>>()
        };
        workspaces.flat_map(offers).collect()
    }
}

/// What `node` of `graph` is, as rules are told.
fn describe(graph: &Graph, node: &Node) -> Declaration {
    let around = graph.around(node).filter(|node| node.declaration.kind == graph::Kind::Module);
    let mut scope: Vec<String> = around.map(|node| node.declaration.name.clone()).collect();
    scope.reverse();
    let signature = &node.declaration.signature;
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
        parent: node.declaration.parent.map(u32::from),
        kind: node.declaration.kind.into(),
        name: node.declaration.name.clone(),
        path: graph.path(node).to_owned(),
        line: node.declaration.lines.first,
        lines: node.declaration.size(),
        public: node.declaration.public,
        params: signature.params.iter().zip(&node.types.params).map(param).collect(),
        returns: signature.returns.clone(),
        makes: node.types.makes.map(|at| declared(graph, at)),
        of: signature.owner.clone(),
        owner: node.types.owner.map(u32::from),
        implements: signature.implements.clone(),
        attributes: node.declaration.attributes.clone(),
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
fn declared(graph: &Graph, at: DeclarationId) -> Declared {
    let node = &graph.nodes[at.index()];
    Declared {
        kind: node.declaration.kind.into(),
        name: node.declaration.name.clone(),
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
        line: one.lines.first,
        last: one.lines.last,
        attribute: one.attribute,
        text: one.text.clone(),
    }
}

/// The package of `graph` with the manifest at `path`.
fn package<'a>(graph: &'a Graph, path: &str) -> Option<&'a graph::Package> {
    graph.packages.iter().find(|package| package.path == path)
}
