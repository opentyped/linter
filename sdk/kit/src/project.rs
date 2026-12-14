use crate::bindings::{
    Request,
    opentyped::linter::{
        process::{self, Output},
        project::{self, Node, Package, Place, Reference, Syntax},
    },
};

/// What a rule applies to, and what it may ask.
#[derive(Debug)]
pub struct Project {
    /// The layers around the check, outermost first; none at the top of the spec.
    pub layers: Vec<String>,
    /// The layers beside the innermost one, itself among them.
    pub beside: Vec<String>,
    /// Every instance of the innermost layer: directories, or files without extension.
    pub instances: Vec<String>,
    /// Every file in it. They can be read: the repository is at `/`.
    pub files: Vec<String>,
    /// The ones in a known language, tests left out.
    pub sources: Vec<String>,
    /// The ones Git does not track yet.
    pub untracked: Vec<String>,
}

impl From<Request> for Project {
    fn from(request: Request) -> Self {
        let Request { layers, beside, instances, files, sources, untracked, .. } = request;
        Self { layers, beside, instances, files, sources, untracked }
    }
}

impl Project {
    /// What `path` declares, itself first, in source order.
    #[must_use]
    pub fn nodes(&self, path: &str) -> Vec<Node> {
        project::nodes(path)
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

    /// The package `path` is in, when a manifest above it says.
    #[must_use]
    pub fn package(&self, path: &str) -> Option<Package> {
        project::packaged(path)
    }

    /// The layers `path` is in, outermost first.
    #[must_use]
    pub fn places(&self, path: &str) -> Vec<Place> {
        project::places(path)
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

    /// Runs `program` in `directory`, a path from the root, when the spec lets this rule.
    ///
    /// # Errors
    ///
    /// When it does not, or the program does not start.
    pub fn run(&self, program: &str, args: &[&str], directory: &str) -> Result<Output, String> {
        let args: Vec<String> = args.iter().map(|arg| (*arg).to_owned()).collect();
        process::run(program, &args, directory)
    }

    /// Runs `tool` of the npm project in `directory`, as it is installed there.
    ///
    /// # Errors
    ///
    /// When the spec does not let this rule run `npx`.
    pub fn npm(&self, tool: &str, args: &[&str], directory: &str) -> Result<Output, String> {
        self.run("npx", &[&["--no-install", tool], args].concat(), directory)
    }
}
