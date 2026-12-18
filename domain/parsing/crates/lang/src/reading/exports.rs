//! What a file exports by another name.

use super::Source;
use crate::{
    ExportMap,
    language::{Capture, Match, Matches},
};

/// What `source` calls things itself that it exports by another name, or by none, as `matches`
/// capture them.
pub(crate) fn exports(source: Source, matches: &Matches) -> ExportMap {
    let nameless = source.language.definition.imports.spelling.nameless.as_deref();
    let exported = |(one, own): (&Match, _)| {
        let name = one.get(Capture::Alias).map(|alias| source.text(alias));
        let name = name.or_else(|| one.get(Capture::Nameless).and(nameless))?;
        Some((name.to_owned(), source.text(own).to_owned()))
    };
    matches.captured(Capture::Export).filter_map(exported).collect()
}
