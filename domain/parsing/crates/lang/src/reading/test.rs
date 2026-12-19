//! A file's test code, known by its test annotations.

use position::Spans;
use tree_sitter::Node;

use super::{Matches, written_on};
use crate::{definition::Capture, text::Text};

/// The test code of a file, as `matches` annotate it, `declares` telling which syntax is a
/// declaration: what a test annotation is said `@of`, else what it is written on.
pub(crate) fn test_code(matches: &Matches, declares: impl Fn(Node) -> bool + Copy) -> Spans {
    let annotations = matches.said().filter(|(_, capture, _)| *capture == Capture::Test);
    let tested = annotations.filter_map(|(one, _, annotation)| {
        one.get(Capture::Of).or_else(|| written_on(annotation, declares))
    });
    tested.map(|node| node.byte_range().into()).collect()
}

/// The modules right below `text` in files of their own that are test code, by their names, as
/// `matches` capture them; `test_code` is what is test code.
pub(crate) fn test_modules(text: Text, matches: &Matches, test_code: &Spans) -> Vec<String> {
    let modules = matches
        .captured(Capture::TestModule)
        .filter(|(_, name)| test_code.hold(name.byte_range().into()));
    modules.map(|(_, name)| text.flat(name)).collect()
}
