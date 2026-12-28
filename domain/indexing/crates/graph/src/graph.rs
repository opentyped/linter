//! The project as a graph: its files, what each declares and names, and where each name leads.

use std::{collections::HashMap, sync::Arc};

use lang::{
    DeclarationId, Language,
    unit::{Renumber as _, declaration::Kind},
};
use packaging::Project;
use source::Code;

use crate::{
    Declaration, FileId, Package, Packages, Reference, Workspaces, declaration, file::File,
    linking, module::Modules, resolve, unit::Units,
};

/// Every file, declaration and reference; those of one file are beside each other.
#[derive(Debug, Default)]
pub struct Graph {
    /// Sorted by path.
    pub files: Vec<File>,
    /// By file, then in source order.
    pub declarations: Vec<Declaration>,
    /// By file, then in source order.
    pub references: Vec<Reference>,
    /// The project's packages.
    pub packages: Packages,
    /// What is read of it, as the spec has them.
    pub languages: Vec<Arc<Language>>,
    /// What says which of them are worked on together.
    pub workspaces: Workspaces,
    /// The paths that were not looked at, but for what Git ignores.
    pub ignored: Vec<String>,
    /// What is written for a type outside of it, by the type.
    pub(crate) owned: HashMap<DeclarationId, Vec<DeclarationId>>,
}

impl Graph {
    /// The file at `path`.
    #[must_use]
    pub fn file(&self, path: &str) -> Option<&File> {
        let at = self.files.binary_search_by(|file| file.path.as_str().cmp(path)).ok()?;
        Some(&self.files[at])
    }

    /// What `file` declares, itself first.
    #[must_use]
    pub fn declarations_of(&self, file: &File) -> &[Declaration] {
        &self.declarations[file.declarations.start as usize..file.declarations.end as usize]
    }

    /// What `file` names.
    #[must_use]
    pub fn references_of(&self, file: &File) -> &[Reference] {
        &self.references[file.references.start as usize..file.references.end as usize]
    }

    /// Adds `file` and its `declarations`, whose numbers follow the ones here.
    pub(crate) fn push(&mut self, mut file: File, declarations: Vec<lang::Declaration>) {
        let (at, first) = (FileId::from(self.files.len() as u32), self.declarations.len() as u32);
        let ids = (first..).map(DeclarationId::from);
        let nodes = ids.zip(declarations).map(|(id, one)| Declaration::new(one, id, at, file.test));
        self.declarations.extend(nodes);
        file.declarations = first..self.declarations.len() as u32;
        self.files.push(file);
    }

    /// Makes test code of the file `file`, and of all it declares.
    fn test(&mut self, file: FileId) {
        let file = &mut self.files[file.index()];
        file.test = true;
        let own = file.declarations.start as usize..file.declarations.end as usize;
        self.declarations[own].iter_mut().for_each(|one| one.test = true);
    }

    /// What is written for each type outside of it, by the type: of each declaration, the type
    /// its types say it is a member of, where that is not what it is in.
    fn owned(&mut self) {
        for one in &self.declarations {
            if let Some(owner) = one.types.owner.filter(|owner| one.syntax.parent != Some(*owner)) {
                self.owned.entry(owner).or_default().push(one.id);
            }
        }
    }

    /// The package `file` is in: of its manifest, else the nearest of its language above it.
    #[must_use]
    pub fn package(&self, file: &File) -> Option<&Package> {
        resolve::holding(&self.packages, file)
    }

    /// The path of the file `node` is in.
    #[must_use]
    pub fn path(&self, node: &Declaration) -> &str {
        &self.files[node.file.index()].path
    }

    /// What is directly in `node`, and, of a type, what is written for it elsewhere: an `impl`
    /// and its methods, a method with a receiver.
    #[must_use]
    pub fn inside(&self, node: &Declaration) -> Vec<&Declaration> {
        let own = self.declarations_of(&self.files[node.file.index()]).iter();
        let own = own.filter(|inner| inner.syntax.parent == Some(node.id));
        let elsewhere = self.owned.get(&node.id).into_iter().flatten();
        own.chain(elsewhere.map(|at| &self.declarations[at.index()])).collect()
    }

    /// What `node` is in one line: its kind and name, what it takes and returns, and its fields or
    /// members: `pub method save(conn: &Conn, count: u32): u32`.
    #[must_use]
    pub fn signature(&self, node: &Declaration) -> String {
        let nodes = self.declarations_of(&self.files[node.file.index()]).iter();
        let parts = nodes.map(|part| &part.syntax).filter(|part| part.parent == Some(node.id));
        let parts = parts.filter(|part| matches!(part.kind, Kind::Field | Kind::EnumMember));
        declaration::signature(&node.syntax, parts)
    }

    /// What `node` is in, innermost first.
    pub fn around<'a>(&'a self, node: &'a Declaration) -> impl Iterator<Item = &'a Declaration> {
        let outer = |node: &&Declaration| {
            node.syntax.parent.map(|parent| &self.declarations[parent.index()])
        };
        std::iter::successors(outer(&node), outer)
    }
}

impl From<Code> for Graph {
    /// Finds out what each name in `code` is, on every core.
    fn from(code: Code) -> Self {
        let Code { mut files, project, languages, left_out } = code;
        // Direct callers may supply paths in any order. File IDs must match binary lookup.
        files.sort_by(|a, b| a.path.cmp(&b.path));
        let Project { packages, workspaces, aliases } = project;
        let ignored = left_out.iter().map(ToString::to_string).collect();
        let mut graph = Self { languages, ignored, ..Self::default() };
        let (mut links, mut locals, mut exports) = (Vec::new(), Vec::new(), Vec::new());
        let (mut namespaces, mut test_modules) = (Vec::new(), Vec::new());
        for source::File { path, parsed, test, unit } in files {
            let unit = unit.after(graph.declarations.len() as u32);
            links.push(unit.links);
            locals.push(unit.locals);
            exports.push(unit.exports);
            namespaces.push(unit.namespaces);
            test_modules.push(unit.test_modules);
            let (pieces, comments, broken) = (unit.pieces, unit.comments, unit.error);
            let mut file = File { path, test, broken, pieces, comments, ..File::default() };
            (file.language, file.revision) = parsed.unzip();
            graph.push(file, unit.declarations);
        }
        let modules = Modules::new(&graph.files, &namespaces);
        modules.tests(&test_modules).for_each(|file| graph.test(file));
        let units = Units {
            files: &graph.files,
            declarations: &graph.declarations,
            links: &links,
            locals: &locals,
            exports: &exports,
            namespaces: &namespaces,
        };
        let found = linking::link(units, modules, &packages, &aliases);
        for (at, (references, types)) in found.into_iter().enumerate() {
            let first = graph.references.len() as u32;
            graph.references.extend(references);
            graph.files[at].references = first..graph.references.len() as u32;
            let own = graph.files[at].declarations.clone();
            let declarations = &mut graph.declarations[own.start as usize..own.end as usize];
            declarations.iter_mut().zip(types).for_each(|(one, types)| one.types = types);
        }
        graph.owned();
        graph.packages = packages;
        graph.workspaces = workspaces;
        graph
    }
}
