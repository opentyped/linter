//! What a file names, and the names it gives.

use super::{Declarations, Source, Tested, imports, locals, references};
use crate::{
    ExportMap, Home, Include, Names,
    language::{Capture, Match, Matches},
};

/// What `source` names and the names it gives, as `matches` capture them, in `declarations`;
/// `tested` marks test code.
pub(crate) fn names(
    source: Source,
    matches: &Matches,
    declarations: &Declarations,
    tested: &Tested,
) -> Names {
    Names {
        references: references(source, matches, declarations),
        imports: imports(source, matches, declarations, tested),
        locals: locals(source, matches, declarations),
        exports: exports(source, matches),
        includes: includes(source, matches, declarations),
        tests: tests(source, matches, tested),
        namespaces: namespaces(source, matches),
    }
}

/// The namespaces `source` is in, each whole: where a name is one in all files, each it says is
/// in the one before; elsewhere the first is the file's.
fn namespaces(source: Source, matches: &Matches) -> Vec<String> {
    let modules = &source.language.definition.imports;
    let most = if modules.here == Home::Nothing { usize::MAX } else { 1 };
    let mut namespaces: Vec<String> = Vec::new();
    for (_, node) in matches.captured(Capture::Namespace).take(most) {
        let outer = namespaces.last().map(|outer| format!("{outer}{}", modules.separator));
        namespaces.push(outer.unwrap_or_default() + &source.line(node));
    }
    namespaces
}

/// What `source` calls things itself that it exports by another name, or by none.
fn exports(source: Source, matches: &Matches) -> ExportMap {
    let nameless = source.language.definition.imports.spelling.nameless.as_deref();
    let exported = |(one, own): (&Match, _)| {
        let name = one.get(Capture::Alias).map(|alias| source.text(alias));
        let name = name.or_else(|| one.get(Capture::Nameless).and(nameless))?;
        Some((name.to_owned(), source.text(own).to_owned()))
    };
    matches.captured(Capture::Export).filter_map(exported).collect()
}

/// The files `source` names by their path from its own directory.
fn includes(source: Source, matches: &Matches, declarations: &Declarations) -> Vec<Include> {
    let include = |(_, path)| Include {
        declaration: declarations.around(path),
        point: path.into(),
        path: source.line(path),
    };
    matches.captured(Capture::Include).map(include).collect()
}

/// The modules right below `source` in files of their own that are test code, by their names.
fn tests(source: Source, matches: &Matches, tested: &Tested) -> Vec<String> {
    let modules = matches.captured(Capture::TestModule).filter(|(_, name)| tested.holds(*name));
    modules.map(|(_, name)| source.line(name)).collect()
}
