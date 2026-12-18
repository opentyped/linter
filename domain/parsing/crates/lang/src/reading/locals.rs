//! The names a file's declarations give of their own.

use std::ops::Range;

use super::{Declarations, Source};
use crate::{
    LocalMap, Span,
    language::{Capture, Match, Matches},
};

/// The names each declaration of `declarations` gives of its own, as `matches` capture them in
/// `source`, and where they are known: in all of it, but where a statement gives them, after it.
pub(crate) fn locals(source: Source, matches: &Matches, declarations: &Declarations) -> LocalMap {
    // What gives names, and where they are known: after `@locals.since`, to the end of
    // `@locals.until`.
    let scope = |one: &Match| {
        let (since, until) = (one.get(Capture::Since)?, one.get(Capture::Until)?);
        let known = Span::from(since.end_byte()..until.end_byte());
        Some((one.get(Capture::Locals)?.byte_range(), known))
    };
    let mut scopes: Vec<(Range<usize>, Span)> = matches.into_iter().filter_map(scope).collect();
    scopes.sort_by_key(|(names, _)| names.start);
    let mut locals = LocalMap::default();
    for (capture, name) in matches.into_iter().flat_map(|one| &one.captures) {
        let Capture::Local(space) = capture else { continue };
        let before = scopes.partition_point(|(names, _)| names.start <= name.start_byte());
        let scope = before.checked_sub(1).map(|at| &scopes[at]);
        let scope = scope.filter(|(names, _)| name.end_byte() <= names.end);
        let known = scope.map_or(Span::ALL, |(_, known)| *known);
        locals.add(declarations.around(*name), *space, source.line(*name), known);
    }
    locals
}
