//! What a file names, and the names it gives.

use super::{ExportMap, Import, Include, LocalMap, Numbered, Reference};

/// What a file names, and the names it gives, not looked up yet.
#[derive(Clone, Debug, Default)]
pub struct Names {
    /// What its code names, in the order it is written.
    pub references: Vec<Reference>,
    /// What it imports, in the order its language's query captures it.
    pub imports: Vec<Import>,
    /// The names its declarations give of their own.
    pub locals: LocalMap,
    /// What it exports by another name.
    pub exports: ExportMap,
    /// The files it names by their path.
    pub includes: Vec<Include>,
    /// Its modules in files of their own that are test code, by their names.
    pub tests: Vec<String>,
    /// The namespaces it is in, the outermost first, each whole: where one is in another, both.
    pub namespaces: Vec<String>,
}

impl Names {
    /// The namespace it is in: the innermost.
    #[must_use]
    pub fn namespace(&self) -> Option<&str> {
        self.namespaces.last().map(String::as_str)
    }
}

impl Numbered for Names {
    fn after(self, first: u32) -> Self {
        Self {
            references: self.references.after(first),
            imports: self.imports.after(first),
            locals: self.locals.after(first),
            includes: self.includes.after(first),
            ..self
        }
    }
}
