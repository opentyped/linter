//! What a file exports by another name.

use super::{Match, Matches};
use crate::{Definition, definition::Capture, text::Text, unit::ExportMap};

/// What `text` calls things itself that it exports by another name, or by none, as `matches`
/// capture them; `definition` names what has none.
pub(crate) fn exports(definition: &Definition, text: Text, matches: &Matches) -> ExportMap {
    let nameless = definition.modules.spelling.nameless.as_deref();
    let exported = |(one, own): (&Match, _)| {
        let name = one.get(Capture::Alias).map(|alias| text.text(alias));
        let name = name.or_else(|| one.get(Capture::Nameless).and(nameless))?;
        Some((name.to_owned(), text.text(own).to_owned()))
    };
    matches.captured(Capture::Export).filter_map(exported).collect()
}
