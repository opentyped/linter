//! Reading a file into a unit: what its language's query captures in its syntax tree, put in
//! words that are the same for every language.

mod annotation;
mod comments;
mod declarations;
mod error;
mod exports;
mod imports;
mod links;
mod locals;
mod matches;
mod namespaces;
mod params;
mod pieces;
mod references;
mod region;
mod test;

use anyhow::Result;
use tree_sitter::Tree;

use self::{
    annotation::{siblings, written_on},
    comments::comments,
    declarations::Declarations,
    error::error,
    exports::exports,
    imports::imports,
    links::links,
    locals::locals,
    matches::{Match, Matches},
    namespaces::namespaces,
    params::ParamTypes,
    pieces::pieces,
    references::references,
    region::Region,
    test::{test_code, test_modules},
};
use crate::{Definition, Unit, dialect::Dialect, text::Text};

/// What `tree`, the syntax of `text`, says, read with `dialect` of the language `definition`
/// defines; `stem` is the file's name without its extension. Each step takes what those before
/// it made.
pub(crate) fn read(
    definition: &Definition,
    dialect: &Dialect,
    tree: &Tree,
    text: &str,
    stem: &str,
) -> Result<Unit> {
    let matches = Matches::of(dialect, tree, text);
    for found in &matches {
        found.check_arguments(&definition.name)?;
    }
    let text = Text { text };
    let declarations = Declarations::read(definition, text, &matches, stem);
    let test_code = test_code(&matches, |node| declarations.declares(node));
    Ok(Unit {
        pieces: pieces(definition, text, &matches, &declarations),
        links: links(definition, text, &matches, &declarations, &test_code),
        locals: locals(text, &matches, &declarations),
        exports: exports(definition, text, &matches),
        namespaces: namespaces(definition, text, &matches),
        test_modules: test_modules(text, &matches, &test_code),
        comments: comments(definition, text, &matches, &declarations),
        error: error(tree, &matches),
        declarations: declarations.into(),
    })
}
