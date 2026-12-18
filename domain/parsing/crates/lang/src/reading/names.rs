//! What a file names.

use super::{Declarations, Matches, Text, imports, references};
use crate::{Include, definition::Capture, spans::Spans, unit::Names};

/// What `text` names, as `matches` capture it, in `declarations`; `test_code` is what is test code.
pub(crate) fn names(
    text: Text,
    matches: &Matches,
    declarations: &Declarations,
    test_code: &Spans,
) -> Names {
    Names {
        references: references(text, matches, declarations),
        imports: imports(text, matches, declarations, test_code),
        includes: includes(text, matches, declarations),
    }
}

/// The files `text` names by their path from its own directory.
fn includes(text: Text, matches: &Matches, declarations: &Declarations) -> Vec<Include> {
    let include = |(_, path)| Include {
        declaration: declarations.around(path),
        point: path.into(),
        path: text.flat(path),
    };
    matches.captured(Capture::Include).map(include).collect()
}
