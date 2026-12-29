//! What a file's code names.

use position::{Span, Spans};
use std::collections::{HashMap, HashSet};

use tree_sitter::Node;

use super::{Declarations, Match, Matches};
use crate::{
    Reference,
    definition::{Capture, ModuleSystem},
    text::{Text, callee_end, point},
    unit::{
        Location, Name,
        piece::Shape,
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
    let comments = matches.captured(Capture::Shape(Shape::Comment));
    let code = text.without_comments(comments.map(|(_, node)| node));
    let text = Text { text: &code };
    let mut references: Vec<Reference> = matches
        .captured(Capture::Tokens)
        .flat_map(|(_, tokens)| paths(modules, text, tokens, declarations))
        .collect();
    references.extend(used(modules, text, matches, declarations));
    references.sort_by_key(|reference| reference.location.span.start);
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
    let callees = callees(text, matches);
    let receivers = matches.spans(Capture::Receiver);
    // A return type can contain several names. None see imports in the function body.
    let returns = matches.captured(Capture::Returns).filter(|_| modules.has_file_modules());
    let outside = matches
        .captured(Capture::Implements)
        .chain(returns)
        .map(|(_, node)| node.byte_range().into())
        .collect();
    let reference = |(role, one, node): (Role, &Match, Node)| {
        let named = one.get(Capture::Name).unwrap_or(node);
        let node = if role == Role::Selector { named } else { node };
        let arguments = one.get(Capture::Arguments);
        let (name, arity) = match role {
            Role::Method | Role::Member if arguments.is_some() => {
                let name = Name { text: text.text(node).to_owned(), member: None, rooted: false };
                (name, arguments.map(argument_count))
            }
            Role::Member | Role::Method => (written(modules, text, one, named).0, None),
            _ => written(modules, text, one, node),
        };
        let bytes = one.bytes(node);
        let start = start(role, bytes, &outside, &receivers);
        // Some queries capture the entire invocation as the reference.
        let name_span = arguments
            .and_then(|args| before_arguments(text, bytes, callee_end(args)))
            .unwrap_or(bytes);
        let called = is_callee(&callees, name_span, role);
        let location = Location { line: point(node).line, span: name_span };
        let declaration = declarations.around(node);
        Reference { declaration, location, name, called, role, start, arity }
    };
    let used = matches
        .references()
        .filter(|(_, one, node)| !given.contains(&node.id()) && !imports.hold(one.bytes(*node)));
    used.map(reference).collect()
}

/// Index callee ranges by their end so a member can match without its receiver.
/// Calls without a captured name or argument boundary provide no evidence.
fn callees(text: Text, matches: &Matches) -> HashMap<usize, usize> {
    let calls = matches.captured(Capture::Shape(Shape::Call));
    calls
        .filter_map(|(one, node)| {
            let span = match one.get(Capture::Name) {
                Some(name) => name.byte_range().into(),
                None => before_arguments(
                    text,
                    one.bytes(node),
                    callee_end(one.get(Capture::Arguments)?),
                )?,
            };
            Some((span.end, span.start))
        })
        .collect()
}

/// The callee ends before the argument list, ignoring intervening whitespace.
fn before_arguments(text: Text, bytes: Span, arguments: usize) -> Option<Span> {
    if !bytes.holds(arguments) {
        return None;
    }
    let start = bytes.start;
    let end = start + text.text[start..arguments].trim_end().len();
    (start < end).then_some(Span { start, end })
}

/// A member reference can capture only the final name of `self.method`.
fn is_callee(callees: &HashMap<usize, usize>, bytes: Span, role: Role) -> bool {
    callees
        .get(&bytes.end)
        .is_some_and(|&start| start == bytes.start || (role == Role::Member && start < bytes.start))
}

/// Names in `outside` start lookup around their declaration. A receiver takes
/// precedence over the surrounding scope for values in its body.
fn start(role: Role, bytes: Span, outside: &Spans, receivers: &Spans) -> Start {
    if outside.hold(bytes) {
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
    let written = match (one.get(Capture::Arguments), one.get(Capture::Name)) {
        (None, Some(name)) if one.has(Capture::Rest) => {
            let owner = one.get(Capture::Type).unwrap_or(node);
            format!("{}{}{}", text.text(owner), modules.separator, text.text(name))
        }
        (None, None) if one.has(Capture::Rest) => {
            let bytes = one.bytes(node);
            text.text[bytes.start..bytes.end].to_owned()
        }
        (arguments, _) => text.called(node, arguments),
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
            location: Location {
                line: point(path[0]).line,
                span: (path[0].start_byte()..path[path.len() - 1].end_byte()).into(),
            },
            name: Name { text, member: None, rooted: false },
            role: Role::Type,
            start: Start::Inside,
            arity: None,
            called: false,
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
        if token.is_extra() && word.trim().is_empty() {
            continue;
        }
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

#[cfg(test)]
mod tests {
    use std::ops::Range;

    use super::{HashMap, Role, Text, before_arguments, is_callee};

    fn call_ranges(
        text: Text,
        calls: impl IntoIterator<Item = (Range<usize>, usize)>,
    ) -> HashMap<usize, usize> {
        calls
            .into_iter()
            .filter_map(|(range, args)| before_arguments(text, range.into(), args))
            .map(|span| (span.end, span.start))
            .collect()
    }

    #[test]
    fn callback_and_nested_call_on_the_same_line() {
        let text = Text { text: "send(work, work ())" };
        let callees = call_ranges(text, [(0..19, 4), (11..18, 16)]);
        assert!(is_callee(&callees, (0..4).into(), Role::Value));
        assert!(!is_callee(&callees, (5..9).into(), Role::Value));
        assert!(is_callee(&callees, (11..15).into(), Role::Value));
    }

    #[test]
    fn typescript_qualified_value_and_this_member_have_different_ranges() {
        let text = Text { text: "api.run(this.run, this.run())" };
        let callees = call_ranges(text, [(0..29, 7), (18..28, 26)]);
        // The whole api.run is a value. Only this.run captures run as a member.
        assert!(is_callee(&callees, (0..7).into(), Role::Value));
        assert!(!is_callee(&callees, (4..7).into(), Role::Value));
        assert!(!is_callee(&callees, (13..16).into(), Role::Member));
        assert!(is_callee(&callees, (23..26).into(), Role::Member));
    }

    #[test]
    fn rust_scoped_paths_can_be_callees_even_with_the_type_role() {
        let text = Text { text: "crate::run(crate::run, crate::run::<u8>())" };
        let mut callees = call_ranges(text, [(0..42, 10), (23..41, 39)]);
        // Rust also captures the generic function's @name without the turbofish.
        callees.insert(33, 23);
        assert!(is_callee(&callees, (0..10).into(), Role::Type));
        assert!(!is_callee(&callees, (11..21).into(), Role::Type));
        assert!(is_callee(&callees, (23..33).into(), Role::Type));
        assert!(!is_callee(&callees, (36..38).into(), Role::Type));
    }

    #[test]
    fn member_or_qualified_callee_excludes_the_receiver() {
        let text = Text { text: "self.run()" };
        let callees = HashMap::from([(8, 0)]);
        assert!(is_callee(&callees, (5..8).into(), Role::Member));
        assert!(!is_callee(&callees, (0..4).into(), Role::Value));
        let whole = before_arguments(text, (0..10).into(), 8);
        assert!(whole.is_some_and(|span| is_callee(&callees, span, Role::Value)));
        assert!(!is_callee(&HashMap::new(), (0..8).into(), Role::Value));
    }
}
