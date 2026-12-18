//! Reading a file into a unit: what its language's query captures in its syntax tree, put in
//! words that are the same for every language.

mod allows;
mod broken;
mod declarations;
mod exports;
mod imports;
mod locals;
mod matches;
mod names;
mod namespaces;
mod params;
mod pieces;
mod references;
mod region;
mod specifier;
mod test;
mod text;

use tree_sitter::Tree;

use self::{
    allows::allows,
    broken::broken,
    declarations::Declarations,
    exports::exports,
    imports::imports,
    locals::locals,
    matches::{Match, Matches},
    names::names,
    namespaces::namespaces,
    params::ParamTypes,
    pieces::pieces,
    references::references,
    region::Region,
    specifier::Specifier,
    test::{siblings, test_code, test_modules, written_on},
    text::Text,
};
use crate::{Language, Unit, language::Dialect};

/// What `tree`, the syntax of `text`, says, read with `dialect` of `language`; `stem` is the
/// file's name without its extension. Each step takes what those before it made.
pub(crate) fn read(
    language: &Language,
    dialect: &Dialect,
    tree: &Tree,
    text: &str,
    stem: &str,
) -> Unit {
    let matches = Matches::of(dialect, tree, text);
    let text = Text { language, text };
    let declarations = Declarations::read(text, &matches, stem);
    let test_code = test_code(&matches, |node| declarations.declares(node));
    Unit {
        pieces: pieces(text, &matches, &declarations),
        names: names(text, &matches, &declarations, &test_code),
        locals: locals(text, &matches, &declarations),
        exports: exports(text, &matches),
        namespaces: namespaces(text, &matches),
        test_modules: test_modules(text, &matches, &test_code),
        allows: allows(text, &matches, &declarations),
        broken: broken(tree, &matches),
        declarations: declarations.into(),
    }
}
