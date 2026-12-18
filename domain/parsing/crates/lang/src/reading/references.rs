//! What a file's code names.

use std::{collections::HashSet, ops::Range};

use tree_sitter::Node;

use super::{Declarations, Source};
use crate::{
    Path, Reference, Sought, Start,
    language::{Capture, Match, Matches},
};

/// What the code of `source` that `matches` capture names, imports left out, and the paths in the
/// tokens of macros, in the order they are written.
pub(crate) fn references(
    source: Source,
    matches: &Matches,
    declarations: &Declarations,
) -> Vec<Reference> {
    let mut references: Vec<Reference> = matches
        .captured(Capture::Tokens)
        .flat_map(|(_, tokens)| paths(source, tokens, declarations))
        .collect();
    references.extend(used(source, matches, declarations));
    references.sort_by_key(|reference| reference.point.byte);
    references
}

/// What code names, imports and names being given left out.
fn used(source: Source, matches: &Matches, declarations: &Declarations) -> Vec<Reference> {
    let mut references = matches.references();
    let captured: HashSet<usize> = references.iter().map(|(.., node)| node.id()).collect();
    // Where a name is given, nothing is named by it.
    let given = matches.captures().filter(|(_, capture, _)| matches!(capture, Capture::Local(_)));
    let given: HashSet<usize> = given.map(|(.., node)| node.id()).collect();
    references.retain(|(.., node)| !given.contains(&node.id()));
    let within = Within {
        imports: matches.spans(Capture::Import),
        given: matches.spans(Capture::Given),
        extended: matches.spans(Capture::Implements),
    };
    let mut end = 0;
    let mut used = Vec::new();
    for (sought, one, node) in references {
        let bytes = one.bytes(node);
        // `a::b` is inside `a::b::c`, and both are captured: the longest counts. Looking
        // up is slow, so only from inside another.
        let inside = bytes.end <= end;
        end = end.max(bytes.end);
        let part = || node.parent().is_some_and(|outer| captured.contains(&outer.id()));
        if (inside && part()) || within.imports.iter().any(|import| holds(import, &bytes)) {
            continue;
        }
        let start = within.start(sought, &bytes);
        used.push(Reference { start, ..reference(source, sought, one, node, declarations) });
    }
    used
}

/// What a name may be written in that says where looking it up starts.
struct Within {
    imports: Vec<Range<usize>>,
    given: Vec<Range<usize>>,
    extended: Vec<Range<usize>>,
}

impl Within {
    /// Where looking up what is `sought` on `bytes` starts.
    fn start(&self, sought: Sought, bytes: &Range<usize>) -> Start {
        let any = |all: &[Range<usize>]| all.iter().any(|one| holds(one, bytes));
        match sought {
            _ if any(&self.extended) => Start::Outside,
            Sought::Type => Start::Inside,
            _ if any(&self.given) => Start::Given,
            _ => Start::Inside,
        }
    }
}

/// Whether `outer` holds all of `bytes`.
fn holds(outer: &Range<usize>, bytes: &Range<usize>) -> bool {
    outer.start <= bytes.start && bytes.end <= outer.end
}

/// The name `one` captures as `node`, `sought` so, in `source`: `Wallet.open()` names
/// `Wallet.open`, `Wallet<T>` names `Wallet`.
fn reference(
    source: Source,
    sought: Sought,
    one: &Match,
    node: Node,
    declarations: &Declarations,
) -> Reference {
    let text = match one.get(Capture::Arguments) {
        None if one.has(Capture::Rest) => source.text[one.bytes(node)].to_owned(),
        arguments => source.called(node, arguments),
    };
    let imports = &source.language.definition.imports;
    let arity = imports.arity(&text);
    let text: String = imports.plain(&text).split_whitespace().collect();
    let (text, rooted) = imports.unrooted(text.trim_end_matches(imports.member()));
    let path = Path { text: text.to_owned(), member: None, rooted };
    Reference {
        declaration: declarations.around(node),
        point: node.into(),
        path,
        sought,
        start: Start::Inside,
        arity,
    }
}

/// The paths right in `tokens`: names joined by what joins a name to what is in it, two or more.
/// Each is of a type.
fn paths(source: Source, tokens: Node, declarations: &Declarations) -> Vec<Reference> {
    let joint = source.language.definition.imports.member();
    let reference = |path: Vec<Node>| {
        let text = path.iter().map(|part| source.text(*part)).collect::<Vec<_>>().join(joint);
        Reference {
            declaration: declarations.around(path[0]),
            point: path[0].into(),
            path: Path { text, member: None, rooted: false },
            sought: Sought::Type,
            start: Start::Inside,
            arity: None,
        }
    };
    let runs = runs(source, tokens, joint).into_iter();
    runs.filter(|path| path.len() > 1).map(reference).collect()
}

/// The names right in `tokens`, in runs that `joint` joins: what is between them, and what is no
/// name, parts them.
fn runs<'t>(source: Source, tokens: Node<'t>, joint: &str) -> Vec<Vec<Node<'t>>> {
    let (mut runs, mut run): (Vec<Vec<Node>>, Vec<Node>) = (Vec::new(), Vec::new());
    let mut joined = false;
    for token in tokens.children(&mut tokens.walk()) {
        let text = source.text(token);
        if text == joint && !run.is_empty() {
            joined = true;
            continue;
        }
        if !joined {
            runs.push(std::mem::take(&mut run));
        }
        let name = text.starts_with(|letter: char| letter.is_alphabetic() || letter == '_');
        run.extend(Some(token).filter(|token| name && token.child_count() == 0));
        joined = false;
    }
    runs.push(run);
    runs
}
