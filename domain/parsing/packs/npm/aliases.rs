//! What a `tsconfig.json` or `jsconfig.json` calls files of the project, and a `package.json`
//! those of its own package: <https://www.typescriptlang.org/tsconfig/#paths>,
//! <https://nodejs.org/api/packages.html#subpath-imports>.

use anyhow::Result;
use pack::{
    Alias, Coverage, Location, Mapping, Path, Reference, Text,
    json::{Document, Value},
};

use crate::offered::leaves;

/// What stands for the directory of the file that takes another.
const ASKER: &str = "${configDir}";

/// `imports`: names only the package itself has.
pub(crate) fn imports(text: &Text) -> Result<Mapping> {
    let document = Document::strict(text)?;
    let aliases = document.root().at("imports").map(|all| {
        let rows = all.entries().map(|(key, value)| {
            let mut paths = Vec::new();
            leaves(value, &mut |path| paths.push(path.to_owned()));
            // Any other is of another package.
            let paths = paths.iter().filter(|path| path.starts_with("./"));
            Alias { name: key.name.to_owned(), targets: paths.map(|path| spot(path)).collect() }
        });
        rows.collect()
    });
    Ok(Mapping { aliases, ..Mapping::default() })
}

/// `paths`, and what else says which files they are for.
pub(crate) fn settings(text: &Text) -> Result<Mapping> {
    let document = Document::settings(text)?;
    let document = document.root();
    let options = document.at("compilerOptions");
    let option = |key: &str| options.and_then(|options| options.at(key));
    let aliases = option("paths").map(|paths| {
        let rows = paths.entries().map(|(key, all)| Alias {
            name: key.name.to_owned(),
            targets: texts(all).map(spot).collect(),
        });
        rows.collect()
    });
    let list = |key: &str| Some(texts(document.at(key)?).map(spot).collect());
    let globs = |key: &str| Some(texts(document.at(key)?).map(glob).collect::<Vec<_>>());
    let refers = document.at("references").into_iter().flat_map(Value::items);
    let refers = refers.filter_map(|one| one.at("path")?.text());
    // A file, or the directory it is in.
    let refers = refers
        .map(|path| Reference::Beside(vec![path.into(), format!("{path}/tsconfig.json").into()]));
    Ok(Mapping {
        extends: document.at("extends").into_iter().flat_map(texts).map(other).collect(),
        references: refers.collect(),
        base: option("baseUrl").and_then(Value::text).map(spot),
        aliases,
        coverage: Coverage {
            files: list("files"),
            include: globs("include"),
            exclude: globs("exclude"),
        },
    })
}

/// A text, or a list of them.
fn texts(value: Value<'_>) -> impl Iterator<Item = &str> {
    value.text().into_iter().chain(value.items().filter_map(Value::text))
}

fn spot(path: &str) -> Location {
    located(path, |path| Path::from(path))
}

/// `path`, made into another, from where it says.
fn located(path: &str, then: impl Fn(&str) -> Path) -> Location {
    match path.strip_prefix(ASKER) {
        Some(rest) => Location::Asker(then(rest.trim_start_matches('/'))),
        None => Location::File(then(path)),
    }
}

/// What `extends` names: a file, whose ending may be left out, or one of a package.
fn other(name: &str) -> Reference {
    if name.starts_with('.') {
        return Reference::Beside(vec![name.into(), format!("{name}.json").into()]);
    }
    // `@scope/name` is all of a name.
    if name.matches('/').count() == usize::from(name.starts_with('@')) {
        return Reference::Package(vec![format!("{name}/tsconfig.json")]);
    }
    Reference::Package(vec![name.to_owned(), format!("{name}.json")])
}

/// What `include` means by `path`: one that ends in no file is a directory, and all that is in it.
fn glob(path: &str) -> Location {
    located(path, |path| {
        let path = path.trim_end_matches('/');
        let last = path.rsplit('/').next().unwrap_or(path);
        if last == "**" || !last.trim_matches('.').contains(['*', '?', '.']) {
            format!("{}/**/*", path.trim_end_matches("/**")).into()
        } else {
            path.into()
        }
    })
}

#[cfg(test)]
mod tests {
    use pack::{Location, Reference, Text};

    use super::{glob, imports, other, settings};

    #[test]
    fn reads_what_tsc_does() -> anyhow::Result<()> {
        let said = settings(&Text::from(
            r#"{ // a comment
            "extends": "./base", "references": [{ "path": "./app" }], "include": ["src"],
            "compilerOptions": { "baseUrl": ".", "paths": { "@/*": ["${configDir}/src/*", "./old/*"], }, }, }"#,
        ))?;
        assert_eq!(said.extends, [Reference::Beside(vec!["./base".into(), "./base.json".into()])]);
        assert_eq!(said.references.len(), 1);
        let include = said.coverage.include.unwrap_or_default();
        assert_eq!(include, [Location::File("src/**/*".into())]);
        let aliases = said.aliases.unwrap_or_default();
        let targets = [Location::Asker("src/*".into()), Location::File("./old/*".into())];
        assert_eq!(aliases[0].targets, targets);
        assert_eq!(other("@a/b"), Reference::Package(vec!["@a/b/tsconfig.json".into()]));
        for (path, all) in
            [("./**", "./**/*"), (".", "./**/*"), ("a/", "a/**/*"), ("a/*.ts", "a/*.ts")]
        {
            assert_eq!(glob(path), Location::File(all.into()));
        }
        let broken = settings(&Text::from("{ \"a\": ")).err();
        assert!(broken.is_some_and(|error| error.to_string().contains("line 1")));
        Ok(())
    }

    #[test]
    fn reads_what_only_the_package_names() -> anyhow::Result<()> {
        let text = r##"{ "imports": { "#db/*": "./src/db/*.js", "#far": { "node": "far" } } }"##;
        let aliases = imports(&Text::from(text))?.aliases.unwrap_or_default();
        let count = aliases.iter().map(|one| (&*one.name, one.targets.len()));
        assert_eq!(count.collect::<Vec<_>>(), [("#db/*", 1), ("#far", 0)]);
        Ok(())
    }
}
