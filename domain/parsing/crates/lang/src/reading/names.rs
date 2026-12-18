//! What a file names.

use super::{Declarations, Source, Tested, imports, references};
use crate::{
    Include, Names,
    language::{Capture, Matches},
};

/// What `source` names, as `matches` capture it, in `declarations`; `tested` marks test code.
pub(crate) fn names(
    source: Source,
    matches: &Matches,
    declarations: &Declarations,
    tested: &Tested,
) -> Names {
    Names {
        references: references(source, matches, declarations),
        imports: imports(source, matches, declarations, tested),
        includes: includes(source, matches, declarations),
    }
}

/// The files `source` names by their path from its own directory.
fn includes(source: Source, matches: &Matches, declarations: &Declarations) -> Vec<Include> {
    let include = |(_, path)| Include {
        declaration: declarations.around(path),
        point: path.into(),
        path: source.line(path),
    };
    matches.captured(Capture::Include).map(include).collect()
}
