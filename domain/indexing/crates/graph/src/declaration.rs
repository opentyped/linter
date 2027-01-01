//! A declaration of the project, placed among all, and its signature: what the types it writes were found to be,
//! and the whole of it in one line, the same in every language: `pub method save(conn: &Conn, count: u32): u32`,
//! `pub class Shop is Store { id: u32 }`.

use std::collections::HashMap;

use itertools::Itertools as _;
use lang::DeclarationId;

use crate::{FileId, Target};

/// Members declared outside the owning type, grouped by the type the linker found.
pub(crate) fn members(declarations: &[Declaration]) -> HashMap<DeclarationId, Vec<DeclarationId>> {
    let mut groups = HashMap::<_, Vec<_>>::new();
    for node in declarations {
        if let Some(owner) = node.types.owner.filter(|owner| node.syntax.parent != Some(*owner)) {
            groups.entry(owner).or_default().push(node.id);
        }
    }
    groups
}

/// A declaration of the project: what its file says of it, numbered among all.
#[derive(Clone, Debug)]
pub struct Declaration {
    /// Its number across the project: files in path order, then as written.
    pub id: DeclarationId,
    /// The file it is in.
    pub file: FileId,
    /// Whether it is test code: as its file says, or because its file or module is.
    pub test: bool,
    /// What its file says of it: its kind, name, lines and signature.
    pub syntax: lang::Declaration,
    /// What the types its signature writes were found to be.
    pub types: Types,
}

impl Declaration {
    /// The one `syntax` says, numbered `id` across the project, in the file `file`; all of it test
    /// code where `test` says so. Nothing is known of its types yet.
    #[must_use]
    pub fn new(syntax: lang::Declaration, id: DeclarationId, file: FileId, test: bool) -> Self {
        let params = vec![ParamType::Unknown; syntax.signature.params.len()];
        let test = test || syntax.is_test();
        let types = Types { params, ..Types::default() };
        Self { id, file, test, syntax, types }
    }

    /// Parents precede their children in the file. The first parent outside the subtree
    /// ends the walk, even when several declarations start on the same line.
    pub(crate) fn children<'a>(&self, file: &'a [Self]) -> impl Iterator<Item = &'a Self> {
        let id = self.id;
        let after = file.partition_point(|node| node.id <= id);
        file[after..]
            .iter()
            .take_while(move |node| node.syntax.parent >= Some(id))
            .filter(move |node| node.syntax.parent == Some(id))
    }

    /// Render a declaration and its own fields or enum members in source order.
    pub(crate) fn signature(&self, file: &[Self]) -> String {
        let mut line = self.header();
        let mut parts = self.children(file).filter(|part| part.syntax.kind.is_member()).peekable();
        if parts.peek().is_some() {
            line.push_str(" { ");
            line.push_str(&parts.map(Self::member).join(", "));
            line.push_str(" }");
        }
        line
    }

    fn header(&self) -> String {
        let lang::Declaration { kind, name, signature, .. } = &self.syntax;
        let visibility = if self.syntax.is_public() { "pub " } else { "" };
        let mut line = format!("{visibility}{kind} {name}{}", self.parameters());
        if let Some(result) = &signature.returns {
            line.push_str(": ");
            line.push_str(&text::flat(result));
        }
        if !signature.implements.is_empty() {
            line.push_str(" is ");
            line.push_str(&signature.implements.iter().map(|name| text::flat(name)).join(", "));
        }
        line
    }

    fn parameters(&self) -> String {
        if !self.syntax.kind.is_callable() {
            return String::new();
        }
        let mut params = self.syntax.signature.params.iter().map(|param| {
            let name = text::flat(&param.name);
            match &param.written {
                Some(kind) => format!("{name}: {}", text::flat(&kind.text)),
                None => name,
            }
        });
        format!("({})", params.join(", "))
    }

    fn member(&self) -> String {
        let name = &self.syntax.name;
        match &self.syntax.signature.returns {
            Some(kind) => format!("{name}: {}", text::flat(kind)),
            None => name.clone(),
        }
    }
}

/// What the types a declaration's signature writes were found to be, among the project's.
#[derive(Clone, Debug, Default)]
pub struct Types {
    /// The type of the project it returns, or its field is of.
    pub makes: Option<DeclarationId>,
    /// The type of the project it is a member of, wherever it is written.
    pub owner: Option<DeclarationId>,
    /// What the type of each of its parameters is.
    pub params: Vec<ParamType>,
    /// Where the type it is written for leads: of an `impl`, the type its name says; of a method
    /// written outside its type, its receiver's.
    pub receiver: Option<Target>,
    /// Of an `impl`, where each name it says it implements leads, in their order.
    pub implemented: Vec<Target>,
}

/// What the type a parameter is written with was found to be.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ParamType {
    /// Not known: not written, or naming what was not found.
    #[default]
    Unknown,
    /// This declaration of the project: of `&Wallet`, not of `Vec<Wallet>`.
    Of(DeclarationId),
    /// Nothing of the project: all it names is from outside.
    Outside,
}
