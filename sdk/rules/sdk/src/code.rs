//! What files declare, do and name. Test code is left out.

use crate::bindings::opentyped::linter::code::{self as given, Kind, Node, Reference, Syntax};

/// What `path` declares, itself first, in source order.
#[must_use]
pub fn nodes(path: &str) -> Vec<Node> {
    given::nodes(path)
}

/// What is directly in `node`, and, of a type, what is written for it elsewhere: an `impl`
/// and its methods, a method with a receiver.
#[must_use]
pub fn inside(node: &Node) -> Vec<Node> {
    given::inside(node.id)
}

/// The code of `path`, in source order: the same tree in every language.
#[must_use]
pub fn tree(path: &str) -> Vec<Syntax> {
    given::tree(path)
}

/// What `path` names.
#[must_use]
pub fn references(path: &str) -> Vec<Reference> {
    given::references(path)
}

/// Whether the language of `path` says each `kind` there is by its syntax alone. Where it
/// does not, none found is not none there.
///
/// # Errors
///
/// With what to tell who asked for a count of them.
pub fn tells(path: &str, kind: Kind) -> Result<(), String> {
    let told = given::tells(path, kind);
    let word = kind.word();
    told.then_some(()).ok_or_else(|| {
        format!("the language of {path} does not say each {word} there is: give a `path`")
    })
}
