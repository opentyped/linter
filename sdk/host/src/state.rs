//! What a rule may ask, answered.

use std::{
    path::{Component, Path},
    process::Command,
    sync::Arc,
};

use graph::{Graph, Target as Place};
use wasmtime::component::ResourceTable;
use wasmtime_wasi::{WasiCtx, WasiCtxView, WasiView};

use crate::{
    bindings::opentyped::linter::{
        process,
        project::{self, Kind, Node, Param, Reference, Shape, Syntax, Target},
    },
    project::Project,
};

/// One run of one rule.
pub(crate) struct State {
    pub(crate) wasi: WasiCtx,
    pub(crate) table: ResourceTable,
    pub(crate) project: Arc<Project>,
    /// The programs the spec lets it run.
    pub(crate) run: Vec<String>,
}

impl State {
    fn graph(&self) -> &Graph {
        &self.project.graph
    }
}

impl WasiView for State {
    fn ctx(&mut self) -> WasiCtxView<'_> {
        WasiCtxView { ctx: &mut self.wasi, table: &mut self.table }
    }
}

impl project::Host for State {
    fn nodes(&mut self, path: String) -> Vec<Node> {
        let graph = self.graph();
        let Some(file) = graph.file(&path) else { return Vec::new() };
        let nodes = graph.nodes_of(file).iter().filter(|node| !node.test);
        nodes.map(|node| describe(graph, node)).collect()
    }

    fn code(&mut self, path: String) -> Vec<Syntax> {
        let graph = self.graph();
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
        let describe = |syntax: &graph::Syntax| Syntax {
            shape: syntax.shape.into(),
            parent: syntax.parent.map(|parent| numbers[parent as usize]),
            node: syntax.node,
            line: syntax.span.first,
            last: syntax.span.last,
            text: syntax.text.clone(),
        };
        left.map(describe).collect()
    }

    fn references(&mut self, path: String) -> Vec<Reference> {
        let graph = self.graph();
        let Some(file) = graph.file(&path) else { return Vec::new() };
        let references = graph.references_of(file).iter().filter(|reference| !reference.test);
        let refer = |reference: &graph::Reference| Reference {
            path: path.clone(),
            line: reference.line,
            text: reference.text.clone(),
            target: match &reference.target {
                Place::File(file) => Target::File(graph.files[*file as usize].path.clone()),
                Place::External(name) => Target::External(name.clone()),
                Place::Unknown => Target::Unknown,
            },
            imported: reference.imported,
            declared: reference.to.map(|to| graph.path(&graph.nodes[to as usize]).to_owned()),
        };
        references.map(refer).collect()
    }

    fn packaged(&mut self, path: String) -> Option<project::Package> {
        let graph = self.graph();
        let package = graph.package(graph.file(&path)?)?;
        let manifest = graph.files[package.file as usize].path.clone();
        Some(project::Package { manifest, called_so: package.called_so })
    }

    fn places(&mut self, path: String) -> Vec<project::Place> {
        let places = spec::place(&self.project.spec.layers, &path).into_iter();
        places
            .map(|place| project::Place { layer: place.layer, instance: place.instance })
            .collect()
    }
}

impl process::Host for State {
    fn root(&mut self) -> String {
        self.project.root.display().to_string()
    }

    fn run(
        &mut self,
        program: String,
        args: Vec<String>,
        directory: String,
    ) -> Result<process::Output, String> {
        if !self.run.contains(&program) {
            return Err(format!("the spec does not let this rule run `{program}`"));
        }
        let inside =
            Path::new(&directory).components().all(|it| matches!(it, Component::Normal(_)));
        if !inside {
            return Err(format!("`{directory}` is not in the repository"));
        }
        let directory = self.project.root.join(directory);
        let output = Command::new(&program).args(args).current_dir(directory).output();
        let output = output.map_err(|error| format!("running `{program}`: {error}"))?;
        let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
        Ok(process::Output {
            // Ended by a signal: no status.
            status: output.status.code().unwrap_or(-1),
            stdout: text(&output.stdout),
            stderr: text(&output.stderr),
        })
    }
}

/// The graph's words as WIT's.
macro_rules! same {
    ($name:ident: $($variant:ident $word:literal),* $(,)?) => {
        impl From<graph::$name> for $name {
            fn from(one: graph::$name) -> Self {
                match one { $(graph::$name::$variant => Self::$variant),* }
            }
        }
    };
}

macro_rules! kinds {
    ($($words:tt)*) => { same!(Kind: $($words)*); };
}

macro_rules! shapes {
    ($($words:tt)*) => { same!(Shape: $($words)*); };
}

contract::kinds!(kinds);
contract::shapes!(shapes);

fn describe(graph: &Graph, node: &graph::Node) -> Node {
    let around = graph.around(node).filter(|node| node.kind == graph::Kind::Module);
    let mut scope: Vec<String> = around.map(|node| node.name.clone()).collect();
    scope.reverse();
    let param =
        |param: &graph::Param| Param { name: param.name.clone(), type_: param.kind.clone() };
    Node {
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
        of: node.signature.of.clone(),
        attributes: node.signature.attributes.clone(),
        scope,
    }
}
