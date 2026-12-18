//! The namespaces a file is in.

use super::{Matches, Text};
use crate::{definition::modules::Home, language::Capture};

/// The namespaces `text` is in, as `matches` capture them, each whole: where a name is one in
/// all files, each it says is in the one before; elsewhere the first is the file's.
pub(crate) fn namespaces(text: Text, matches: &Matches) -> Vec<String> {
    let modules = &text.language.definition.modules;
    let most = if modules.home == Home::Nothing { usize::MAX } else { 1 };
    let mut namespaces: Vec<String> = Vec::new();
    for (_, node) in matches.captured(Capture::Namespace).take(most) {
        let outer = namespaces.last().map(|outer| format!("{outer}{}", modules.separator));
        namespaces.push(outer.unwrap_or_default() + &text.flat(node));
    }
    namespaces
}
