//! What a rule may ask of code, answered.

use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

use graph::{Graph, Target as Place};
use spec::place;

use crate::{
    bindings::opentyped::linter::code::{
        Declaration, Declared, Host, Kind, Name, Origin, Param, Piece, Reference, Shape, Target,
    },
    located::located,
    project::Project,
};

/// The code of a project.
pub(crate) struct Code {
    project: Arc<Project>,
    /// What was said of things in several files, by the first of them: a file is in one such thing.
    spread: HashMap<u32, Vec<String>>,
}

impl Code {
    pub(crate) fn new(project: Arc<Project>) -> Self {
        Self { project, spread: HashMap::new() }
    }

    /// One of `files` for each place they are in.
    fn several(&mut self, files: &[u32]) -> Vec<String> {
        let Some(first) = files.first() else { return Vec::new() };
        let project = Arc::clone(&self.project);
        let one_each = || {
            let mut seen = HashSet::new();
            let files = files.iter().map(|file| &project.graph.files[*file as usize]);
            let files = files.filter(|file| {
                let places = place(&project.spec.layers, located(file));
                seen.insert(places.into_iter().last().map(|place| place.instance))
            });
            files.map(|file| file.path.clone()).collect()
        };
        self.spread.entry(*first).or_insert_with(one_each).clone()
    }
}

impl Host for Code {
    fn declarations(&mut self, path: String) -> Vec<Declaration> {
        let graph = &self.project.graph;
        let Some(file) = graph.file(&path) else { return Vec::new() };
        let nodes = graph.nodes_of(file).iter().filter(|node| !node.test);
        nodes.map(|node| describe(graph, node)).collect()
    }

    fn members(&mut self, declaration: u32) -> Vec<Declaration> {
        let graph = &self.project.graph;
        let Some(node) = graph.nodes.get(declaration as usize) else { return Vec::new() };
        let nodes = graph.inside(node).into_iter().filter(|node| !node.test);
        nodes.map(|node| describe(graph, node)).collect()
    }

    fn pieces(&mut self, path: String) -> Vec<Piece> {
        let graph = &self.project.graph;
        let Some(file) = graph.file(&path) else { return Vec::new() };
        // Test code goes; what is left is numbered again.
        let test = |syntax: &&graph::Syntax| graph.nodes[syntax.node as usize].test;
        let mut numbers = Vec::with_capacity(file.syntax.len());
        let mut kept = 0;
        for syntax in &file.syntax {
            numbers.push(kept);
            kept += u32::from(!test(&syntax));
        }
        let left = file.syntax.iter().filter(|syntax| !test(syntax));
        let describe = |syntax: &graph::Syntax| Piece {
            shape: syntax.shape.into(),
            parent: syntax.parent.map(|parent| numbers[parent as usize]),
            node: syntax.node,
            line: syntax.span.first,
            last: syntax.span.last,
            attribute: syntax.attribute,
            text: syntax.text.clone(),
        };
        left.map(describe).collect()
    }

    fn references(&mut self, path: String) -> Vec<Reference> {
        let project = Arc::clone(&self.project);
        let graph = &project.graph;
        let Some(file) = graph.file(&path) else { return Vec::new() };
        let references = graph.references_of(file).iter().filter(|reference| !reference.test);
        let spell = |reference: &graph::Reference, name: &graph::Spelled| Name {
            text: name.text.clone(),
            parts: graph.parts(reference, name),
        };
        let mut aim = |target: &Place| match target {
            Place::File(file) => Target::File(graph.files[*file as usize].path.clone()),
            Place::Several(files) => Target::Several(self.several(files)),
            Place::External(name) => Target::External(name.clone()),
            Place::Library(name) => Target::Library(name.clone()),
            Place::Unknown => Target::Unknown,
        };
        let refer = |reference: &graph::Reference| Reference {
            path: path.clone(),
            line: reference.line,
            name: spell(reference, &reference.name),
            origins: reference
                .origins
                .iter()
                .map(|origin| Origin {
                    name: spell(reference, &origin.name),
                    target: aim(&origin.target),
                })
                .collect(),
            target: aim(&reference.target),
            imported: reference.imported,
            declared: reference.to.map(|to| graph.path(&graph.nodes[to as usize]).to_owned()),
        };
        references.map(refer).collect()
    }

    fn tells(&mut self, path: String, kind: Kind) -> bool {
        let file = self.project.graph.file(&path).and_then(|file| file.language.as_ref());
        // What has no language has no declarations.
        let kinds = graph::Kind::ALL.iter().filter(|one| Kind::from(**one) == kind);
        file.is_none_or(|language| kinds.copied().all(|kind| language.tells(kind)))
    }

    fn is_spoken(&mut self, kind: Kind) -> bool {
        let mut languages = self.project.graph.languages.iter();
        let is = |one: &&graph::Kind| Kind::from(**one) == kind;
        let word = graph::Kind::ALL.iter().find(is).map(|one| one.as_str());
        word.is_some_and(|word| languages.any(|language| !language.lacks(word)))
    }
}

/// The graph's words as WIT's.
macro_rules! same {
    ($name:ident: $($variant:ident),* $(,)?) => {
        impl From<graph::$name> for $name {
            fn from(one: graph::$name) -> Self {
                match one { $(graph::$name::$variant => Self::$variant),* }
            }
        }
    };
}

same!(Kind: File, Module, Class, Struct, Union, Interface, Trait, Impl, Enum, EnumMember, TypeAlias, Function, Method, Field, Constant, Variable, Macro);
same!(Shape: Branch, Arm, Match, Loop, Closure, Call, Return, Literal, Comment);

fn describe(graph: &Graph, node: &graph::Node) -> Declaration {
    let around = graph.around(node).filter(|node| node.kind == graph::Kind::Module);
    let mut scope: Vec<String> = around.map(|node| node.name.clone()).collect();
    scope.reverse();
    let declared = |node: u32| {
        let node = &graph.nodes[node as usize];
        let path = graph.path(node).to_owned();
        Declared { kind: node.kind.into(), name: node.name.clone(), path }
    };
    let param = |param: &graph::Param| Param {
        name: param.name.clone(),
        type_: param.kind.clone(),
        of: param.of.map(declared),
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
        params: node.signature.params.iter().map(param).collect(),
        returns: node.signature.kind.clone(),
        makes: node.signature.makes.map(declared),
        of: node.signature.of.clone(),
        owner: node.signature.owner,
        implements: node.signature.implements.clone(),
        attributes: node.signature.attributes.clone(),
        scope,
    }
}
