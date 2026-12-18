//! The modules a file is in, and those of its own that are test code.

use super::{Matches, Text};
use crate::{definition::modules::Home, language::Capture, spans::Spans};

/// The namespaces `text` is in, as `matches` capture them, each whole: where a name is one in
/// all files, each it says is in the one before; elsewhere the first is the file's.
pub(crate) fn namespaces(text: Text, matches: &Matches) -> Vec<String> {
    let modules = &text.language.definition.modules;
    let most = if modules.home == Home::Nothing { usize::MAX } else { 1 };
    let mut namespaces: Vec<String> = Vec::new();
    for (_, node) in matches.captured(Capture::Namespace).take(most) {
        let outer = namespaces.last().map(|outer| format!("{outer}{}", modules.separator));
        namespaces.push(outer.unwrap_or_default() + &text.line(node));
    }
    namespaces
}

/// The modules right below `text` in files of their own that are test code, by their names, as
/// `matches` capture them; `test_code` is what is test code.
pub(crate) fn test_modules(text: Text, matches: &Matches, test_code: &Spans) -> Vec<String> {
    let modules = matches
        .captured(Capture::TestModule)
        .filter(|(_, name)| test_code.hold(name.byte_range().into()));
    modules.map(|(_, name)| text.line(name)).collect()
}
