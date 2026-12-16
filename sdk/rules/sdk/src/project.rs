use std::{cell::RefCell, collections::HashMap};

use crate::bindings::{
    Request,
    opentyped::linter::{
        process::{self, Output},
        project::{self, Kind, Node, Package, Place, Reference, Syntax},
    },
    opentyped::packages::manifests::{Dependency, Offer},
};

/// What a rule applies to, and what it may ask.
#[derive(Debug)]
// linter:allow each -- 18 methods, one for each question of the contract
pub struct Project {
    /// The layers around the check, outermost first; none at the top of the spec.
    pub layers: Vec<String>,
    /// The layers beside the innermost one, itself among them, and those inside each:
    /// `runtime`, `runtime/host`.
    pub beside: Vec<String>,
    /// The layers inside it, or all of them, in the same way.
    pub within: Vec<String>,
    /// Every instance of the innermost layer: directories or files.
    pub instances: Vec<String>,
    /// Every file in it. They can be read: the repository is at `/`.
    pub files: Vec<String>,
    /// The ones in a known language, tests left out.
    pub sources: Vec<String>,
    /// The ones Git does not track yet.
    pub untracked: Vec<String>,
    /// What was asked of files already: it is asked of few, and often.
    known: RefCell<Known>,
}

#[derive(Debug, Default)]
struct Known {
    packages: HashMap<String, Option<Package>>,
    places: HashMap<String, Vec<Place>>,
}

impl From<Request> for Project {
    fn from(request: Request) -> Self {
        let Request { layers, beside, within, instances, files, sources, untracked, .. } = request;
        Self {
            layers,
            beside,
            within,
            instances,
            files,
            sources,
            untracked,
            known: RefCell::default(),
        }
    }
}

impl Project {
    /// What the file at `path` says, when it is text.
    ///
    /// # Errors
    ///
    /// When it cannot be read.
    pub fn text(&self, path: &str) -> Result<Option<String>, String> {
        match std::fs::read_to_string(std::path::Path::new("/").join(path)) {
            Ok(text) => Ok(Some(text)),
            Err(error) if error.kind() == std::io::ErrorKind::InvalidData => Ok(None),
            Err(error) => Err(format!("{path}: {error}")),
        }
    }

    /// Whether a language of the spec has `path`: there is nothing to ask of another but its
    /// text.
    #[must_use]
    pub fn is_known(&self, path: &str) -> bool {
        project::is_known(path)
    }

    /// Whether the repository has a file at `path`: one that the spec ignores too.
    #[must_use]
    pub fn exists(&self, path: &str) -> bool {
        project::exists(path)
    }

    /// `words`, kinds joined by `|`, when each is one that a language here has.
    ///
    /// # Errors
    ///
    /// With the first that is not: what asks for it is true of whatever is written.
    pub fn kinds(&self, words: String) -> Result<String, String> {
        for word in words.split('|') {
            let kind = Kind::ALL.iter().find(|kind| kind.word() == word);
            let kind =
                kind.ok_or_else(|| format!("`{word}` is no kind: {}", Kind::WORDS.join(", ")))?;
            if !self.sources.is_empty() && !project::is_spoken(*kind) {
                return Err(format!("no language here has a `{word}`"));
            }
        }
        Ok(words)
    }

    /// What `path` declares, itself first, in source order.
    #[must_use]
    pub fn nodes(&self, path: &str) -> Vec<Node> {
        project::nodes(path)
    }

    /// What is directly in `node`, and, of a type, what is written for it elsewhere: an `impl`
    /// and its methods, a method with a receiver.
    #[must_use]
    pub fn inside(&self, node: &Node) -> Vec<Node> {
        project::inside(node.id)
    }

    /// Whether what `one` declares could be in `other`: they are of one package, or both of none,
    /// and so of the one project there is; and where there are layers, in the same.
    #[must_use]
    pub fn together(&self, one: &str, other: &str) -> bool {
        let package = |path: &str| self.package(path).map(|package| package.manifest);
        let place = |path: &str| self.places(path).pop().map(|place| place.instance);
        place(one) == place(other) && package(one) == package(other)
    }

    /// The code of `path`, in source order: the same tree in every language.
    #[must_use]
    pub fn code(&self, path: &str) -> Vec<Syntax> {
        project::code(path)
    }

    /// What `path` names.
    #[must_use]
    pub fn references(&self, path: &str) -> Vec<Reference> {
        project::references(path)
    }

    /// Whether the language of `path` says each `kind` there is by its syntax alone. Where it
    /// does not, none found is not none there.
    ///
    /// # Errors
    ///
    /// With what to tell who asked for a count of them.
    pub fn tells(&self, path: &str, kind: Kind) -> Result<(), String> {
        let told = project::tells(path, kind);
        let word = kind.word();
        told.then_some(()).ok_or_else(|| {
            format!("the language of {path} does not say each {word} there is: give a `path`")
        })
    }

    /// The package `path` is in, when a manifest above it says.
    #[must_use]
    pub fn package(&self, path: &str) -> Option<Package> {
        let packages = &mut self.known.borrow_mut().packages;
        if let Some(known) = packages.get(path) {
            return known.clone();
        }
        packages.entry(path.to_owned()).or_insert_with(|| project::packaged(path)).clone()
    }

    /// What the manifest at `path` says it needs, what it inherits filled in.
    #[must_use]
    pub fn dependencies(&self, path: &str) -> Vec<Dependency> {
        project::dependencies(path)
    }

    /// What the manifest at `path` takes instead of what others, or it itself, ask for.
    #[must_use]
    pub fn replacements(&self, path: &str) -> Vec<Dependency> {
        project::replacements(path)
    }

    /// What the workspaces that the package of the manifest at `path` is in have for it to
    /// inherit, each with the file that says so.
    #[must_use]
    pub fn offered(&self, path: &str) -> Vec<(String, Offer)> {
        project::offered(path)
    }

    /// The layers `path` is in, outermost first.
    #[must_use]
    pub fn places(&self, path: &str) -> Vec<Place> {
        let places = &mut self.known.borrow_mut().places;
        if let Some(known) = places.get(path) {
            return known.clone();
        }
        places.entry(path.to_owned()).or_insert_with(|| project::places(path)).clone()
    }

    /// `path`, as a program run in `directory` printed it, from the repository's root.
    #[must_use]
    pub fn from_root(&self, directory: &str, path: &str) -> String {
        if !path.starts_with('/') && !directory.is_empty() {
            return format!("{directory}/{path}");
        }
        let inside = path.strip_prefix(&process::root()).and_then(|path| path.strip_prefix('/'));
        inside.unwrap_or(path).to_owned()
    }

    /// Runs `program` in `directory`, a path from the root, when the spec lets this rule. One
    /// with a `/` is a file of the repository, in `directory` or the nearest one above it.
    ///
    /// # Errors
    ///
    /// When it does not, or the program does not start.
    pub fn run(&self, program: &str, args: &[&str], directory: &str) -> Result<Output, String> {
        let args: Vec<String> = args.iter().map(|arg| (*arg).to_owned()).collect();
        process::run(program, &args, directory)
    }
}
