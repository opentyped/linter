//! Reading a file into a unit: what its language's query captures in its syntax tree, put in
//! words that are the same for every language.

mod allows;
mod broken;
mod declarations;
mod declared;
mod exports;
mod imports;
mod locals;
mod matches;
mod modules;
mod names;
mod node;
mod params;
mod pieces;
mod references;
mod region;
mod specifier;
mod tested;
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
    matches::{Match, Matches},
    modules::{namespaces, test_modules},
    names::names,
    node::{marked, row, siblings},
    params::ParamTypes,
    pieces::pieces,
    references::references,
    region::Region,
    specifier::Specifier,
    tested::Tested,
    text::Text,
};
use crate::{
    Language, Unit,
    language::{Capture, Dialect},
};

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
    let declarations = declarations(text, &matches, stem);
    let tested = Tested::of(&matches);
    Unit {
        pieces: pieces(text, &matches, &declarations),
        names: names(text, &matches, &declarations, &tested),
        locals: locals(text, &matches, &declarations),
        exports: exports(text, &matches),
        namespaces: namespaces(text, &matches),
        test_modules: test_modules(text, &matches, &tested),
        allows: allows(text, &matches, &declarations),
        broken: broken(tree, &matches),
        declarations: declarations.into(),
    }
}

/// The declarations `matches` capture in `text`, called `stem`, with all that is said of each:
/// what is written in clauses made one, where each starts with its comments, the owner of each
/// member, what of each is test code, and the type each makes.
fn declarations(text: Text, matches: &Matches, stem: &str) -> Declarations {
    let regions = Region::all(matches, |capture| match capture {
        Capture::Kind(kind) => Some(kind),
        _ => None,
    });
    let (mut declarations, map) = Declarations::declare(text, stem, &regions);
    declarations.describe(text, matches, &map);
    if text.language.definition.syntax.clauses {
        declarations.join_clauses();
    }
    declarations.lead(text, matches);
    declarations.own();
    declarations.count_tests();
    declarations.make(text, matches);
    declarations
}
