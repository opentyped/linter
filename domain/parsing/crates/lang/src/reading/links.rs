//! What a file links to.

use super::{Declarations, Matches, imports, references};
use crate::{
    Definition, Include,
    definition::Capture,
    text::{Text, point},
    unit::{Links, piece::Shape},
};
use position::Spans;

/// For names, mask the first `@comment` in each match if the grammar marks it as an extra.
/// File paths use the original text.
pub(crate) fn links(
    definition: &Definition,
    text: Text,
    matches: &Matches,
    declarations: &Declarations,
    test_code: &Spans,
) -> Links {
    let comments = matches.captured(Capture::Shape(Shape::Comment));
    let code = text.without_comments(comments.map(|(_, node)| node));
    let masked = Text { text: &code };
    Links {
        references: references(&definition.modules, masked, matches, declarations),
        imports: imports(definition, masked, matches, declarations, test_code),
        includes: includes(text, matches, declarations),
    }
}

/// The files `text` names by their path from its own directory.
fn includes(text: Text, matches: &Matches, declarations: &Declarations) -> Vec<Include> {
    let include = |(_, path)| Include {
        declaration: declarations.around(path),
        point: point(path),
        path: text.flat(path),
    };
    matches.captured(Capture::Include).map(include).collect()
}
