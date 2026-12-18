//! What a `tsconfig.json` or `jsconfig.json` calls files of the project, and a `package.json`
//! those of its own package: <https://www.typescriptlang.org/tsconfig/#paths>,
//! <https://nodejs.org/api/packages.html#subpath-imports>.

use anyhow::Result;
use pack::{
    Alias, Aliasing, Covers, Other, Spot, Text,
    json::{Document, Value},
};

use crate::offered::leaves;

/// What stands for the directory of the file that takes another.
const ASKER: &str = "${configDir}";

/// `imports`: names only the package itself has.
pub(crate) fn imports(text: &Text) -> Result<Aliasing> {
    let document = Document::strict(text)?;
    let names = document.root().at("imports").map(|all| {
        let rows = all.entries().map(|(key, value)| {
            let mut paths = Vec::new();
            leaves(value, &mut |path| paths.push(path.to_owned()));
            // Any other is of another package.
            let paths = paths.iter().filter(|path| path.starts_with("./"));
            Alias { name: key.name.to_owned(), paths: paths.map(|path| spot(path)).collect() }
        });
        rows.collect()
    });
    Ok(Aliasing { names, ..nothing() })
}

/// `paths`, and what else says which files they are for.
pub(crate) fn settings(text: &Text) -> Result<Aliasing> {
    let document = Document::settings(text)?;
    let document = document.root();
    let options = document.at("compilerOptions");
    let option = |key: &str| options.and_then(|options| options.at(key));
    let names = option("paths").map(|paths| {
        let rows = paths.entries().map(|(key, all)| Alias {
            name: key.name.to_owned(),
            paths: texts(all).map(spot).collect(),
        });
        rows.collect()
    });
    let list = |key: &str| Some(texts(document.at(key)?).map(spot).collect());
    let globs = |key: &str| Some(texts(document.at(key)?).map(glob).collect::<Vec<_>>());
    let refers = document.at("references").into_iter().flat_map(Value::items);
    let refers = refers.filter_map(|one| one.at("path")?.text());
    // A file, or the directory it is in.
    let refers =
        refers.map(|path| Other::Beside(vec![path.into(), format!("{path}/tsconfig.json")]));
    Ok(Aliasing {
        extends: document.at("extends").into_iter().flat_map(texts).map(other).collect(),
        refers: refers.collect(),
        base: option("baseUrl").and_then(Value::text).map(spot),
        names,
        covers: Covers {
            files: list("files"),
            include: globs("include"),
            exclude: globs("exclude"),
        },
    })
}

const fn nothing() -> Aliasing {
    let covers = Covers { files: None, include: None, exclude: None };
    Aliasing { extends: Vec::new(), refers: Vec::new(), base: None, names: None, covers }
}

/// A text, or a list of them.
fn texts(value: Value<'_>) -> impl Iterator<Item = &str> {
    value.text().into_iter().chain(value.items().filter_map(Value::text))
}

fn spot(path: &str) -> Spot {
    let asker = path.strip_prefix(ASKER);
    let path = asker.map_or(path, |rest| rest.trim_start_matches('/'));
    Spot { path: path.to_owned(), asker: asker.is_some() }
}

/// What `extends` names: a file, whose ending may be left out, or one of a package.
fn other(name: &str) -> Other {
    let files = |name: &str| vec![name.to_owned(), format!("{name}.json")];
    if name.starts_with('.') {
        return Other::Beside(files(name));
    }
    // `@scope/name` is all of a name.
    if name.matches('/').count() == usize::from(name.starts_with('@')) {
        return Other::Packaged(vec![format!("{name}/tsconfig.json")]);
    }
    Other::Packaged(files(name))
}

/// What `include` means by `path`: one that ends in no file is a directory, and all that is in it.
fn glob(path: &str) -> Spot {
    let Spot { path, asker } = spot(path);
    let path = path.trim_end_matches('/');
    let last = path.rsplit('/').next().unwrap_or(path);
    let path = if last == "**" || !last.trim_matches('.').contains(['*', '?', '.']) {
        format!("{}/**/*", path.trim_end_matches("/**"))
    } else {
        path.to_owned()
    };
    Spot { path, asker }
}

#[cfg(test)]
mod tests {
    use pack::{Other, Text};

    use super::{glob, imports, other, settings};

    #[test]
    fn reads_what_tsc_does() -> anyhow::Result<()> {
        let said = settings(&Text::from(
            r#"{ // a comment
            "extends": "./base", "references": [{ "path": "./app" }], "include": ["src"],
            "compilerOptions": { "baseUrl": ".", "paths": { "@/*": ["${configDir}/src/*", "./old/*"], }, }, }"#,
        ))?;
        assert_eq!(said.extends, [Other::Beside(vec!["./base".into(), "./base.json".into()])]);
        assert_eq!(said.refers.len(), 1);
        let include = said.covers.include.unwrap_or_default();
        assert_eq!(include[0].path, "src/**/*");
        let names = said.names.unwrap_or_default();
        let paths = names[0].paths.iter().map(|spot| (&*spot.path, spot.asker));
        assert_eq!(paths.collect::<Vec<_>>(), [("src/*", true), ("./old/*", false)]);
        assert_eq!(other("@a/b"), Other::Packaged(vec!["@a/b/tsconfig.json".into()]));
        for (path, all) in
            [("./**", "./**/*"), (".", "./**/*"), ("a/", "a/**/*"), ("a/*.ts", "a/*.ts")]
        {
            assert_eq!(glob(path).path, all);
        }
        let broken = settings(&Text::from("{ \"a\": ")).err();
        assert!(broken.is_some_and(|error| error.to_string().contains("line 1")));
        Ok(())
    }

    #[test]
    fn reads_what_only_the_package_names() -> anyhow::Result<()> {
        let text = r##"{ "imports": { "#db/*": "./src/db/*.js", "#far": { "node": "far" } } }"##;
        let names = imports(&Text::from(text))?.names.unwrap_or_default();
        let count = names.iter().map(|one| (&*one.name, one.paths.len()));
        assert_eq!(count.collect::<Vec<_>>(), [("#db/*", 1), ("#far", 0)]);
        Ok(())
    }
}
