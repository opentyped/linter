//! `unique`: in one package, one name is one type: who reads `Package` need not ask which.
//!
//! ```kdl
//! unique "struct|enum|class"
//! ```

use std::collections::BTreeMap;

use sdk::{Finding, Line, Path, Place, Programs, Repository, Setting, Verdict, declaration::Kinds};

fn check(setting: &Setting, place: &Place, repository: &Repository, _: &Programs) -> Verdict {
    let kinds: Kinds = setting.argument()?.parse()?;
    repository.languages().admit(&kinds, place)?;
    let mut first: BTreeMap<(Path, String), (&Path, Line)> = BTreeMap::new();
    let mut found = Vec::new();
    for path in &place.sources {
        // What no manifest has is together in what is checked.
        let package =
            repository.file(path).package.map(|package| package.manifest).unwrap_or_default();
        let declarations = repository.code(path).declarations().into_iter();
        for declaration in declarations.filter(|declaration| kinds.has(declaration.symbol.kind)) {
            let key = (package.clone(), declaration.symbol.name.clone());
            let (there, line) = *first.entry(key).or_insert((path, declaration.span.first));
            if (there, line) == (path, declaration.span.first) {
                continue;
            }
            let message = format!("`{}` is in {there} too", declaration.symbol.name);
            found.push(
                Finding::at(path, declaration.span.first, message)
                    .hint("name each for what it is, or make them one"),
            );
        }
    }
    Ok(found)
}

sdk::rule!(check);
