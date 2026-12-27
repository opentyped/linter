//! What a file's code names.

use position::{Span, Spans};
use std::collections::HashSet;

use tree_sitter::Node;

use super::{Declarations, Match, Matches};
use crate::{
    Reference,
    definition::{Capture, ModuleSystem},
    text::{Text, point},
    unit::{
        Name,
        reference::{Role, Start},
    },
};

/// What the code of `text` that `matches` capture names, imports left out, and the paths in the
/// tokens of macros, in the order they are written, read as `modules` writes paths.
pub(crate) fn references(
    modules: &ModuleSystem,
    text: Text,
    matches: &Matches,
    declarations: &Declarations,
) -> Vec<Reference> {
    let mut references: Vec<Reference> = matches
        .captured(Capture::Tokens)
        .flat_map(|(_, tokens)| paths(modules, text, tokens, declarations))
        .collect();
    references.extend(used(modules, text, matches, declarations));
    references.sort_by_key(|reference| reference.point.byte);
    references
}

/// What code names, the widest of each syntax: not a name being given, or what is in an import.
fn used(
    modules: &ModuleSystem,
    text: Text,
    matches: &Matches,
    declarations: &Declarations,
) -> Vec<Reference> {
    let given = matches.captures().filter(|(_, capture, _)| matches!(capture, Capture::Local(_)));
    let given: HashSet<usize> = given.map(|(.., node)| node.id()).collect();
    let imports = matches.spans(Capture::Import);
    let (extended, receivers) =
        (matches.spans(Capture::Implements), matches.spans(Capture::Receiver));
    let reference = |(role, one, node): (Role, &Match, Node)| {
        let (name, arity) = if role == Role::Method {
            let count = one.get(Capture::Arguments).map(argument_count);
            (Name { text: text.text(node).to_owned(), member: None, rooted: false }, count)
        } else {
            written(modules, text, one, node)
        };
        let start = start(role, one.bytes(node), &extended, &receivers);
        let (declaration, point) = (declarations.around(node), point(node));
        Reference { declaration, point, name, role, start, arity }
    };
    let used = matches
        .references()
        .filter(|(_, one, node)| !given.contains(&node.id()) && !imports.hold(one.bytes(*node)));
    used.map(reference).collect()
}

/// Where looking up what stands as `role` on `bytes` starts: outside its declaration where it is
/// in what that extends, one of `extended`; in the receiver where it is no type and is in code
/// with one, one of `receivers`; else in its declaration.
fn start(role: Role, bytes: Span, extended: &Spans, receivers: &Spans) -> Start {
    if extended.hold(bytes) {
        Start::Outside
    } else if role != Role::Type && receivers.hold(bytes) {
        Start::Receiver
    } else {
        Start::Inside
    }
}

/// The name `one` captures as `node`, in `text`, and how many generic arguments it is written
/// with, as `modules` writes names: `Wallet.open()` names `Wallet.open`, `Wallet<T>` names
/// `Wallet`.
fn written(modules: &ModuleSystem, text: Text, one: &Match, node: Node) -> (Name, Option<usize>) {
    let written = match one.get(Capture::Arguments) {
        None if one.has(Capture::Rest) => {
            let bytes = one.bytes(node);
            text.text[bytes.start..bytes.end].to_owned()
        }
        arguments => text.called(node, arguments),
    };
    let plain: String = modules.plain(&written).split_whitespace().collect();
    let (plain, rooted) = modules.unrooted(plain.trim_end_matches(modules.member()));
    (Name { text: plain.to_owned(), member: None, rooted }, modules.arity(&written))
}

/// The paths right in `tokens`: names joined by what joins a name to what is in it in `modules`,
/// two or more. Each is of a type.
fn paths(
    modules: &ModuleSystem,
    text: Text,
    tokens: Node,
    declarations: &Declarations,
) -> Vec<Reference> {
    let joint = modules.member();
    let reference = |path: Vec<Node>| {
        let text = path.iter().map(|part| text.text(*part)).collect::<Vec<_>>().join(joint);
        Reference {
            declaration: declarations.around(path[0]),
            point: point(path[0]),
            name: Name { text, member: None, rooted: false },
            role: Role::Type,
            start: Start::Inside,
            arity: None,
        }
    };
    let runs = runs(text, tokens, joint).into_iter();
    runs.filter(|path| path.len() > 1).map(reference).collect()
}

/// The names right in `tokens`, in runs that `joint` joins: what is between them, and what is no
/// name, parts them.
fn runs<'t>(text: Text, tokens: Node<'t>, joint: &str) -> Vec<Vec<Node<'t>>> {
    let (mut runs, mut run): (Vec<Vec<Node>>, Vec<Node>) = (Vec::new(), Vec::new());
    let mut joined = false;
    for token in tokens.children(&mut tokens.walk()) {
        let word = text.text(token);
        if word == joint && !run.is_empty() {
            joined = true;
            continue;
        }
        if !joined {
            runs.push(std::mem::take(&mut run));
        }
        let name = word.starts_with(|letter: char| letter.is_alphabetic() || letter == '_');
        run.extend(Some(token).filter(|token| name && token.child_count() == 0));
        joined = false;
    }
    runs.push(run);
    runs
}

fn argument_count(arguments: Node) -> usize {
    let mut cursor = arguments.walk();
    arguments.named_children(&mut cursor).filter(|node| !node.is_extra()).count()
}
