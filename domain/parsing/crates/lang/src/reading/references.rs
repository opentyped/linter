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

/// Combine name uses outside bindings and imports with paths in macro tokens, in source order.
pub(crate) fn references(
    modules: &ModuleSystem,
    masked: Text,
    matches: &Matches,
    declarations: &Declarations,
) -> Vec<Reference> {
    let mut references: Vec<Reference> = matches
        .captured(Capture::Tokens)
        .flat_map(|(_, tokens)| paths(modules, masked, tokens, declarations))
        .collect();
    references.extend(used(modules, masked, matches, declarations));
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
    let callees = Callees::of(text, matches);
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
        let name_span =
            arguments.and_then(|args| text.callee_span(bytes, callee_end(args))).unwrap_or(bytes);
        let called = callees.contains(name_span, role);
        let location = Location { line: point(node).line, span: name_span };
        let declaration = declarations.around(node);
        Reference { declaration, location, name, called, role, start, arity }
    };
    let used = matches
        .references()
        .filter(|(_, one, node)| !given.contains(&node.id()) && !imports.hold(one.bytes(*node)));
    used.map(reference).collect()
}

/// Callee spans captured in one file, before name resolution.
struct Callees {
    start_by_end: HashMap<usize, usize>,
}

impl Callees {
    /// An explicit name wins. An unnamed call needs a usable argument boundary.
    fn of(text: Text, matches: &Matches) -> Self {
        let calls = matches.captured(Capture::Shape(Shape::Call));
        calls
            .filter_map(|(one, node)| {
                if let Some(name) = one.get(Capture::Name) {
                    return Some(name.byte_range().into());
                }
                let arguments = one.get(Capture::Arguments)?;
                text.callee_span(one.bytes(node), callee_end(arguments))
            })
            .collect()
    }

    /// Only a member can omit the receiver and match just the end of `self.run`.
    fn contains(&self, bytes: Span, role: Role) -> bool {
        self.start_by_end.get(&bytes.end).is_some_and(|&start| {
            start == bytes.start || (role == Role::Member && start < bytes.start)
        })
    }
}

impl FromIterator<Span> for Callees {
    fn from_iter<T: IntoIterator<Item = Span>>(iter: T) -> Self {
        // For calls ending at the same byte, the last capture decides the start.
        let start_by_end = iter.into_iter().map(|span| (span.end, span.start)).collect();
        Self { start_by_end }
    }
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

    use super::{Callees, Role, Span, Text};

    fn call_ranges(text: Text, calls: impl IntoIterator<Item = (Range<usize>, usize)>) -> Callees {
        calls.into_iter().filter_map(|(range, args)| text.callee_span(range.into(), args)).collect()
    }

    #[test]
    fn callback_and_nested_call_on_the_same_line() {
        let text = Text { text: "send(work, work ())" };
        let callees = call_ranges(text, [(0..19, 4), (11..18, 16)]);
        assert!(callees.contains((0..4).into(), Role::Value));
        assert!(!callees.contains((5..9).into(), Role::Value));
        assert!(callees.contains((11..15).into(), Role::Value));
    }

    #[test]
    fn typescript_qualified_value_and_this_member_have_different_ranges() {
        let text = Text { text: "api.run(this.run, this.run())" };
        let callees = call_ranges(text, [(0..29, 7), (18..28, 26)]);
        // The whole api.run is a value. Only this.run captures run as a member.
        assert!(callees.contains((0..7).into(), Role::Value));
        assert!(!callees.contains((4..7).into(), Role::Value));
        assert!(!callees.contains((13..16).into(), Role::Member));
        assert!(callees.contains((23..26).into(), Role::Member));
    }

    #[test]
    fn rust_scoped_paths_can_be_callees_even_with_the_type_role() {
        let text = Text { text: "crate::run(crate::run, crate::run::<u8>())" };
        // Rust also captures the generic function's @name without the turbofish.
        let callees = call_ranges(text, [(0..42, 10), (23..41, 39), (23..41, 33)]);
        assert!(callees.contains((0..10).into(), Role::Type));
        assert!(!callees.contains((11..21).into(), Role::Type));
        assert!(callees.contains((23..33).into(), Role::Type));
        assert!(!callees.contains((36..38).into(), Role::Type));
    }

    #[test]
    fn member_or_qualified_callee_excludes_the_receiver() {
        let text = Text { text: "self.run()" };
        let callees = Callees::from_iter([(0..8).into()]);
        assert!(callees.contains((5..8).into(), Role::Member));
        assert!(!callees.contains((0..4).into(), Role::Value));
        let whole = text.callee_span((0..10).into(), 8);
        assert!(whole.is_some_and(|span| callees.contains(span, Role::Value)));
        assert!(!Callees::from_iter([]).contains((0..8).into(), Role::Value));
    }

    #[test]
    fn last_start_wins() {
        let whole = Span::from(0..8);
        let member = Span::from(5..8);
        let short = Callees::from_iter([whole, member]);
        assert!(short.contains(member, Role::Value));
        assert!(!short.contains(whole, Role::Member));
        let long = Callees::from_iter([member, whole]);
        assert!(!long.contains(member, Role::Value));
        assert!(long.contains(member, Role::Member));
    }

    #[test]
    fn empty_callee_span() {
        let text = Text { text: "self.run  ()" };
        for (bytes, boundary) in [(0..12, 0), (8..12, 10), (0..8, 8), (5..8, 4), (0..8, 9)] {
            assert_eq!(text.callee_span(bytes.into(), boundary), None);
        }
    }
}
