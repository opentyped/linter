//! What a rule may ask, answered.

use std::{
    collections::{HashMap, HashSet},
    path::{Component, Path, PathBuf},
    process::Command,
    sync::Arc,
};

use graph::{Graph, Target as Place};
use packager::{Dependency, Offer, Purpose};
use spec::{Located, place};
use wasmtime::component::ResourceTable;
use wasmtime_wasi::{WasiCtx, WasiCtxView, WasiView};

use crate::{
    bindings::opentyped::linter::{
        process,
        project::{
            self, Declared, Kind, Node, Origin, Param, Reference, Shape, Spelled, Syntax, Target,
        },
    },
    located::located,
    project::Project,
};

/// One run of one rule.
// linter:allow each -- the contract asks all 18 of one type
pub(crate) struct State {
    pub(crate) wasi: WasiCtx,
    pub(crate) table: ResourceTable,
    pub(crate) project: Arc<Project>,
    /// The commands the spec lets it run: a program, and what its arguments start with.
    pub(crate) run: Vec<String>,
    /// Those of them it asked for.
    pub(crate) ran: Vec<String>,
    /// What was said of things in several files, by the first of them: a file is in one such thing.
    pub(crate) spread: HashMap<u32, Vec<String>>,
}

impl State {
    fn graph(&self) -> &Graph {
        &self.project.graph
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

    fn inside(&mut self, node: u32) -> Vec<Node> {
        let graph = self.graph();
        let Some(node) = graph.nodes.get(node as usize) else { return Vec::new() };
        let nodes = graph.inside(node).into_iter().filter(|node| !node.test);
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
        let spell = |reference: &graph::Reference, name: &graph::Spelled| Spelled {
            text: name.text.clone(),
            parts: graph.parts(reference, name),
        };
        let mut aim = |target: &Place| match target {
            Place::File(file) => Target::File(graph.files[*file as usize].path.clone()),
            Place::Several(files) => Target::Several(self.several(files)),
            Place::External(name) => Target::External(name.clone()),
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
        let file = self.graph().file(&path).and_then(|file| file.language.as_ref());
        // What has no language has no declarations.
        let kinds = graph::Kind::ALL.iter().filter(|one| Kind::from(**one) == kind);
        file.is_none_or(|language| kinds.copied().all(|kind| language.tells(kind)))
    }

    fn is_known(&mut self, path: String) -> bool {
        self.graph().file(&path).is_some_and(|file| file.language.is_some())
    }

    fn exists(&mut self, path: String) -> bool {
        let graph = self.graph();
        graph.file(&path).is_some() || graph.ignored.contains(&path)
    }

    fn is_spoken(&mut self, kind: Kind) -> bool {
        let mut languages = self.graph().languages.iter();
        let is = |one: &&graph::Kind| Kind::from(**one) == kind;
        let word = graph::Kind::ALL.iter().find(is).map(|one| one.as_str());
        word.is_some_and(|word| languages.any(|language| !language.lacks(word)))
    }

    fn packaged(&mut self, path: String) -> Option<project::Package> {
        let graph = self.graph();
        let package = graph.package(graph.file(&path)?)?;
        let called_so = package.calls_so();
        Some(project::Package { manifest: package.path.clone(), called_so })
    }

    fn dependencies(&mut self, manifest: String) -> Vec<Dependency> {
        let package = self.graph().packages.iter().find(|package| package.path == manifest);
        let needs = package.into_iter().flat_map(|package| &package.manifest.dependencies);
        // What it does not need itself is there to be named, and for nothing to be said of.
        needs.filter(|one| one.purpose != Some(Purpose::Indirect)).cloned().collect()
    }

    fn replacements(&mut self, path: String) -> Vec<Dependency> {
        let graph = self.graph();
        let packages = graph.packages.iter().filter(|package| package.path == path);
        let workspaces = graph.workspaces.iter().filter(|workspace| workspace.path == path);
        let own = packages.flat_map(|package| &package.manifest.instead);
        let all = own.chain(workspaces.flat_map(|workspace| &workspace.says.instead));
        all.map(|one| one.by.clone()).collect()
    }

    fn offered(&mut self, manifest: String) -> Vec<(String, Offer)> {
        let graph = self.graph();
        let package = graph.packages.iter().find(|package| package.path == manifest);
        let around = package.into_iter().flat_map(|package| &package.inherits);
        let around = around.map(|at| &graph.workspaces[*at]);
        let each = |one: &graph::Workspace| {
            let path = one.path.clone();
            one.says.offers.clone().into_iter().map(move |offer| (path.clone(), offer))
        };
        around.flat_map(each).collect()
    }

    fn places(&mut self, path: String) -> Vec<project::Place> {
        let file = self.graph().file(&path);
        let file = file.map_or(Located { path: &path, joined: false }, located);
        let places = place(&self.project.spec.layers, file).into_iter();
        places
            .map(|place| project::Place {
                layer: place.layer,
                instance: place.instance,
                level: place.level.map(project::Level::from),
            })
            .collect()
    }
}

impl From<spec::Level> for project::Level {
    fn from(level: spec::Level) -> Self {
        match level {
            spec::Level::Std => Self::Std,
            spec::Level::External => Self::External,
            spec::Level::Domain => Self::Domain,
            spec::Level::Entrypoint => Self::Entrypoint,
        }
    }
}

impl packager::manifests::Host for State {}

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
        let Some(command) = self.run.iter().find(|command| starts(command, &program, &args)) else {
            let all = [std::slice::from_ref(&program), &args].concat().join(" ");
            return Err(format!("the spec does not let this rule run `{all}`"));
        };
        self.ran.push(command.clone());
        let inside = |path: &str| {
            Path::new(path).components().all(|part| matches!(part, Component::Normal(_)))
        };
        if !inside(&directory) {
            return Err(format!("`{directory}` is not in the repository"));
        }
        let root = &self.project.root;
        let directory = root.join(directory);
        let file = if program.contains('/') {
            if !inside(&program) {
                return Err(format!("`{program}` is not in the repository"));
            }
            let above = directory.ancestors().take_while(|above| above.starts_with(root));
            let found = above.map(|above| above.join(&program)).find(|file| file.is_file());
            found.ok_or_else(|| format!("there is no `{program}` in or above the directory"))?
        } else {
            PathBuf::from(&program)
        };
        let output = Command::new(file).args(args).current_dir(directory).output();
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

/// Whether `program` with `args` is `command`, or that with more after it.
fn starts(command: &str, program: &str, args: &[String]) -> bool {
    let mut given = std::iter::once(program).chain(args.iter().map(String::as_str));
    command.split_whitespace().all(|word| given.next() == Some(word))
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

kind::kinds!(kinds);
kind::shapes!(shapes);

fn describe(graph: &Graph, node: &graph::Node) -> Node {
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
        makes: node.signature.makes.map(declared),
        of: node.signature.of.clone(),
        owner: node.signature.owner,
        implements: node.signature.implements.clone(),
        attributes: node.signature.attributes.clone(),
        scope,
    }
}
