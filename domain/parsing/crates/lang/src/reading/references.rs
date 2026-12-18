//! What a file's code names.

use std::collections::HashSet;

use tree_sitter::Node;

use super::{Declarations, Match, Matches, Text};
use crate::{Name, Reference, Role, Span, Start, language::Capture};

/// What the code of `text` that `matches` capture names, imports left out, and the paths in the
/// tokens of macros, in the order they are written.
pub(crate) fn references(
    text: Text,
    matches: &Matches,
    declarations: &Declarations,
) -> Vec<Reference> {
    let mut references: Vec<Reference> = matches
        .captured(Capture::Tokens)
        .flat_map(|(_, tokens)| paths(text, tokens, declarations))
        .collect();
    references.extend(used(text, matches, declarations));
    references.sort_by_key(|reference| reference.point.byte);
    references
}

/// What code names, imports and names being given left out.
fn used(text: Text, matches: &Matches, declarations: &Declarations) -> Vec<Reference> {
    let mut references = matches.references();
    let captured: HashSet<usize> = references.iter().map(|(.., node)| node.id()).collect();
    // Where a name is given, nothing is named by it.
    let given = matches.captures().filter(|(_, capture, _)| matches!(capture, Capture::Local(_)));
    let given: HashSet<usize> = given.map(|(.., node)| node.id()).collect();
    references.retain(|(.., node)| !given.contains(&node.id()));
    let within = Within {
        imports: matches.spans(Capture::Import),
        receivers: matches.spans(Capture::Receiver),
        extended: matches.spans(Capture::Implements),
    };
    let mut end = 0;
    let mut used = Vec::new();
    for (role, one, node) in references {
        let bytes = one.bytes(node);
        // `a::b` is inside `a::b::c`, and both are captured: the longest counts. Looking
        // up is slow, so only from inside another.
        let inside = bytes.end <= end;
        end = end.max(bytes.end);
        let part = || node.parent().is_some_and(|outer| captured.contains(&outer.id()));
        if (inside && part()) || within.imports.iter().any(|import| import.contains(bytes)) {
            continue;
        }
        let start = within.start(role, bytes);
        used.push(Reference { start, ..reference(text, role, one, node, declarations) });
    }
    used
}

/// What a name may be written in that says where looking it up starts.
struct Within {
    imports: Vec<Span>,
    receivers: Vec<Span>,
    extended: Vec<Span>,
}

impl Within {
    /// Where looking up what stands as `role` on `bytes` starts.
    fn start(&self, role: Role, bytes: Span) -> Start {
        let any = |all: &[Span]| all.iter().any(|one| one.contains(bytes));
        match role {
            _ if any(&self.extended) => Start::Outside,
            Role::Type => Start::Inside,
            _ if any(&self.receivers) => Start::Receiver,
            _ => Start::Inside,
        }
    }
}

/// The name `one` captures as `node`, as `role`, in `text`: `Wallet.open()` names
/// `Wallet.open`, `Wallet<T>` names `Wallet`.
fn reference(
    text: Text,
    role: Role,
    one: &Match,
    node: Node,
    declarations: &Declarations,
) -> Reference {
    let written = match one.get(Capture::Arguments) {
        None if one.has(Capture::Rest) => text.span(one.bytes(node)).to_owned(),
        arguments => text.called(node, arguments),
    };
    let imports = &text.language.definition.imports;
    let arity = imports.arity(&written);
    let plain: String = imports.plain(&written).split_whitespace().collect();
    let (plain, rooted) = imports.unrooted(plain.trim_end_matches(imports.member()));
    let name = Name { text: plain.to_owned(), member: None, rooted };
    Reference {
        declaration: declarations.around(node),
        point: node.into(),
        name,
        role,
        start: Start::Inside,
        arity,
    }
}

/// The paths right in `tokens`: names joined by what joins a name to what is in it, two or more.
/// Each is of a type.
fn paths(text: Text, tokens: Node, declarations: &Declarations) -> Vec<Reference> {
    let joint = text.language.definition.imports.member();
    let reference = |path: Vec<Node>| {
        let text = path.iter().map(|part| text.text(*part)).collect::<Vec<_>>().join(joint);
        Reference {
            declaration: declarations.around(path[0]),
            point: path[0].into(),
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
