//! Reading a file into a unit: what its language's query captures in its syntax tree, put in
//! words that are the same for every language.

mod allows;
mod broken;
mod declarations;
mod declared;
mod exports;
mod imports;
mod locals;
mod marks;
mod matches;
mod modules;
mod names;
mod node;
mod params;
mod pieces;
mod references;
mod region;
mod specifier;
mod text;

use tree_sitter::Tree;

use self::{
    allows::allows,
    broken::broken,
    declarations::Declarations,
    declared::Declared,
    exports::exports,
    imports::imports,
    locals::locals,
    marks::{marked, test_code},
    matches::{Match, Matches},
    modules::{namespaces, test_modules},
    names::names,
    node::{row, siblings},
    params::ParamTypes,
    pieces::pieces,
    references::references,
    region::Region,
    specifier::Specifier,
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
