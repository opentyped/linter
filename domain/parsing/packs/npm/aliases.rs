//! What a `tsconfig.json` or `jsconfig.json` calls files of the project, and a `package.json`
//! those of its own package: <https://www.typescriptlang.org/tsconfig/#paths>,
//! <https://nodejs.org/api/packages.html#subpath-imports>.

use anyhow::Result;
use pack::{
    Text,
    alias::{Alias, Coverage, File, Location, Settings},
    json::{Document, Value},
};

use crate::offered::leaves;

/// What stands for the directory of the file that takes another.
const ASKER: &str = "${configDir}";

/// `imports`: names only the package itself has.
pub(crate) fn imports(text: &Text) -> Result<Settings> {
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
    Ok(Settings { aliases, ..Settings::default() })
}

/// `paths`, and what else says which files they are for.
pub(crate) fn settings(text: &Text) -> Result<Settings> {
    let document = Document::jsonc(text)?;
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
    let refers =
        refers.map(|path| File::Beside(vec![path.to_owned(), format!("{path}/tsconfig.json")]));
    Ok(Settings {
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
    located(path, str::to_owned)
}

/// `path`, made into another, from where it says.
fn located(path: &str, then: impl Fn(&str) -> String) -> Location {
    match path.strip_prefix(ASKER) {
        Some(rest) => Location::Asker(then(rest.trim_start_matches('/'))),
        None => Location::Writer(then(path)),
    }
}

/// What `extends` names: a file, whose ending may be left out, or one of a package.
fn other(name: &str) -> File {
    if name.starts_with('.') {
        return File::Beside(vec![name.to_owned(), format!("{name}.json")]);
    }
    // `@scope/name` is all of a name.
    if name.matches('/').count() == usize::from(name.starts_with('@')) {
        return File::Package(vec![format!("{name}/tsconfig.json")]);
    }
    File::Package(vec![name.to_owned(), format!("{name}.json")])
}

/// What `include` means by `path`: one that ends in no file is a directory, and all that is in it.
fn glob(path: &str) -> Location {
    located(path, |path| {
        let path = path.trim_end_matches('/');
        let last = path.rsplit('/').next().unwrap_or(path);
        if last == "**" || !last.trim_matches('.').contains(['*', '?', '.']) {
            format!("{}/**/*", path.trim_end_matches("/**"))
        } else {
            path.to_owned()
        }
    })
}

#[cfg(test)]
mod tests {
    use pack::{
        Text,
        alias::{File, Location},
    };

    use super::{glob, imports, other, settings};

    #[test]
    fn reads_what_tsc_does() -> anyhow::Result<()> {
        let said = settings(&Text::from(
            r#"{ // a comment
            "extends": "./base", "references": [{ "path": "./app" }], "include": ["src"],
            "compilerOptions": { "baseUrl": ".", "paths": { "@/*": ["${configDir}/src/*", "./old/*"], }, }, }"#,
        ))?;
        assert_eq!(said.extends, [File::Beside(vec!["./base".into(), "./base.json".into()])]);
        assert_eq!(said.references.len(), 1);
        let include = said.coverage.include.unwrap_or_default();
        assert_eq!(include, [Location::Writer("src/**/*".into())]);
        let aliases = said.aliases.unwrap_or_default();
        let targets = [Location::Asker("src/*".into()), Location::Writer("./old/*".into())];
        assert_eq!(aliases[0].targets, targets);
        assert_eq!(other("@a/b"), File::Package(vec!["@a/b/tsconfig.json".into()]));
        for (path, all) in
            [("./**", "./**/*"), (".", "./**/*"), ("a/", "a/**/*"), ("a/*.ts", "a/*.ts")]
        {
            assert_eq!(glob(path), Location::Writer(all.into()));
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
