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
mod nested;
mod params;
mod pieces;
mod references;
mod source;
mod specifier;
mod tested;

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
    nested::Nested,
    params::ParamTypes,
    pieces::pieces,
    references::references,
    source::{Source, marked, row, siblings},
    specifier::Specifier,
    tested::Tested,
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
    let source = Source { language, text };
    let matches = Matches::of(dialect, tree, text);
    let declarations = declarations(source, &matches, stem);
    let tested = Tested::of(&matches);
    Unit {
        pieces: pieces(source, &matches, &declarations),
        names: names(source, &matches, &declarations, &tested),
        locals: locals(source, &matches, &declarations),
        exports: exports(source, &matches),
        namespaces: namespaces(source, &matches),
        test_modules: test_modules(source, &matches, &tested),
        allows: allows(source, &matches, &declarations),
        broken: broken(tree, &matches),
        declarations: declarations.into(),
    }
}

/// The declarations `matches` capture in `source`, called `stem`, with all that is said of each:
/// what is written in clauses made one, where each starts with its comments, the owner of each
/// member, what of each is test code, and the type each makes.
fn declarations(source: Source, matches: &Matches, stem: &str) -> Declarations {
    let nested = Nested::all(matches, |capture| match capture {
        Capture::Kind(kind) => Some(kind),
        _ => None,
    });
    let (mut declarations, map) = Declarations::declare(source, stem, &nested);
    declarations.describe(source, matches, &map);
    if source.language.definition.syntax.clauses {
        declarations.join_clauses();
    }
    declarations.lead(source, matches);
    declarations.own();
    declarations.count_tests();
    declarations.make(source, matches);
    declarations
}
