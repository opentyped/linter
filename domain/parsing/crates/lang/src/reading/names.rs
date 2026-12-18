//! What a file names.

use super::{Declarations, Matches, Tested, Text, imports, references};
use crate::{Include, Names, language::Capture};

/// What `text` names, as `matches` capture it, in `declarations`; `tested` marks test code.
pub(crate) fn names(
    text: Text,
    matches: &Matches,
    declarations: &Declarations,
    tested: &Tested,
) -> Names {
    Names {
        references: references(text, matches, declarations),
        imports: imports(text, matches, declarations, tested),
        includes: includes(text, matches, declarations),
    }
}

/// The files `text` names by their path from its own directory.
fn includes(text: Text, matches: &Matches, declarations: &Declarations) -> Vec<Include> {
    let include = |(_, path)| Include {
        declaration: declarations.around(path),
        point: path.into(),
        path: text.line(path),
    };
    matches.captured(Capture::Include).map(include).collect()
}
