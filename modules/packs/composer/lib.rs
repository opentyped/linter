//! What a `composer.json` says: <https://getcomposer.org/doc/04-schema.md>.

use anyhow::Result;
use document::Value;
use pack::{Dependency, Manifest, Purpose, Replacement, Source, Version, Workspace};

const TABLES: [(&str, Purpose); 2] =
    [("require", Purpose::Use), ("require-dev", Purpose::Development)];

/// What the manifest that is `text` says.
fn read(text: &str, _: &[String]) -> Result<Manifest> {
    let document = Value::json(text)?;
    let listed = |(table, purpose): &(&str, Purpose)| {
        // PHP itself and its extensions are no packages: a package is `vendor/name`.
        let packages = document.rows(table).filter(|(name, ..)| name.contains('/'));
        let one = |(name, line, how): (&str, u32, &Value)| Dependency {
            // Code names namespaces, whatever their package is called.
            called: None,
            version: Version::read(how.text()),
            source: Source::Together,
            ..Dependency::new(name, line).of(*purpose)
        };
        packages.map(one).collect::<Vec<_>>()
    };
    let repositories = repositories(&document);
    let local = repositories.iter().filter(|(_, kind, _)| *kind == "path");
    // One of another registry is as published as any.
    let far = repositories.iter().filter(|(_, kind, _)| !matches!(*kind, "path" | "composer"));
    let far = far.map(|(line, _, url)| Dependency {
        called: None,
        source: Source::Address((*url).to_owned()),
        ..Dependency::new(url, *line)
    });
    Ok(Manifest {
        called: None,
        version: Version::read(document.text_at("version")),
        workspace: Some(Workspace::new(local.map(|(.., url)| (*url).to_owned()))),
        dependencies: TABLES.iter().flat_map(listed).collect(),
        instead: far.map(Replacement::from).collect(),
        ..Manifest::new(document.text_at("name").map(str::to_owned))
    })
}

/// Where else packages are taken from: the line, the kind and the address of each.
fn repositories(document: &Value) -> Vec<(u32, &str, &str)> {
    let named = document.rows("repositories").map(|(_, line, one)| (line, one));
    let all = document.items("repositories").chain(named);
    all.filter_map(|(line, one)| Some((line, one.text_at("type")?, one.text_at("url")?))).collect()
}

/// A package that is in a directory of `repositories` is taken from there, or not at all:
/// <https://getcomposer.org/doc/articles/repository-priorities.md>.
const fn fits(_: Option<&str>, _: &str) -> Option<bool> {
    Some(true)
}

pack::packager!(read, fits = fits);

#[cfg(test)]
mod tests {
    use anyhow::Result;
    use pack::Source;

    use super::read;

    #[test]
    fn says_what_is_a_package() -> Result<()> {
        let text = r#"{ "require": { "php": "^8", "ext-json": "*", "a/b": "1" },
            "repositories": [{ "type": "vcs", "url": "https://x.y/z" }, { "packagist.org": false }] }"#;
        let said = read(text, &[])?;
        assert_eq!((said.dependencies.len(), &*said.dependencies[0].package), (1, "a/b"));
        assert_eq!(said.instead[0].by.source, Source::Address("https://x.y/z".to_owned()));
        assert_eq!(said.instead.len(), 1);
        Ok(())
    }
}
