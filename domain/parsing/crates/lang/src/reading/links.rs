//! What a file links to.

use super::{Declarations, Matches, imports, references};
use crate::{
    Definition, Include,
    definition::Capture,
    text::{Text, point},
    unit::Links,
};
use position::Spans;

/// What `text` links to, as `matches` capture it, in `declarations`, read as `definition` writes
/// names; `test_code` is what is test code.
pub(crate) fn links(
    definition: &Definition,
    text: Text,
    matches: &Matches,
    declarations: &Declarations,
    test_code: &Spans,
) -> Links {
    Links {
        references: references(&definition.modules, text, matches, declarations),
        imports: imports(definition, text, matches, declarations, test_code),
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
