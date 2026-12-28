//! The local names and receivers of a file's declarations.

use super::{Declarations, Match, Matches};
use crate::{definition::Capture, text::Text, unit::LocalMap};
use position::Span;

/// The names each declaration of `declarations` gives of its own, as `matches` capture them in
/// `text`, and where they are known: in all of it, but where a statement gives them, after it.
pub(crate) fn locals(text: Text, matches: &Matches, declarations: &Declarations) -> LocalMap {
    // What gives names, and where they are known: after `@locals.since`, to the end of
    // `@locals.until`.
    let scope = |one: &Match| {
        let (since, until) = (one.get(Capture::LocalsSince)?, one.get(Capture::LocalsUntil)?);
        let known = Span::from(since.end_byte()..until.end_byte());
        Some((Span::from(one.get(Capture::Locals)?.byte_range()), known))
    };
    let mut scopes: Vec<(Span, Span)> = matches.into_iter().filter_map(scope).collect();
    scopes.sort_by_key(|(names, _)| names.start);
    let mut locals = LocalMap::default();
    for (_, capture, name) in matches.captures() {
        let space = match capture {
            Capture::Local(space) => space,
            Capture::ReceiverForm(form) => {
                locals.set_receiver(declarations.around(name), form);
                continue;
            }
            Capture::ImplOwner => {
                locals.set_impl_owner(declarations.around(name), text.flat(name));
                continue;
            }
            _ => continue,
        };
        let before = scopes.partition_point(|(names, _)| names.start <= name.start_byte());
        let declaration = declarations.around(name);
        let preceding = &scopes[..before];
        let Some((names, _)) = preceding.last().filter(|(names, _)| name.end_byte() <= names.end)
        else {
            locals.add(declaration, space, text.flat(name), Span::ALL);
            continue;
        };
        // One binding can be visible in disjoint ranges, as in a list comprehension.
        for (_, known) in preceding.iter().rev().take_while(|(other, _)| other == names) {
            locals.add(declaration, space, text.flat(name), *known);
        }
    }
    locals
}
