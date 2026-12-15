//! What a `composer.json` says: <https://getcomposer.org/doc/04-schema.md>.

use anyhow::{Context as _, Result};
use pack::{Dependency, Manifest, Purpose, Replacement, Source, Version, Workspace};
use saphyr::{LoadableYamlNode as _, MarkedYaml, SafelyIndex as _};

const TABLES: [(&str, Purpose); 2] =
    [("require", Purpose::Use), ("require-dev", Purpose::Development)];

/// What the manifest that is `text` says.
fn read(text: &str, _: &[String]) -> Result<Manifest> {
    // JSON is YAML, and this keeps the lines.
    let document =
        MarkedYaml::load_from_str(text)?.into_iter().next().context("an empty composer.json")?;
    let listed = |(table, purpose): &(&str, Purpose)| {
        // PHP itself and its extensions are no packages: a package is `vendor/name`.
        let packages = document.get(*table).into_iter().flat_map(rows);
        let packages = packages.filter(|(name, ..)| name.contains('/'));
        let one = |(name, line, how): (&str, u32, &MarkedYaml)| Dependency {
            // Code names namespaces, whatever their package is called.
            called: None,
            version: Version::read(how.data.as_str()),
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
        version: Version::read(said(&document, "version")),
        workspace: Some(Workspace::new(local.map(|(.., url)| (*url).to_owned()))),
        dependencies: TABLES.iter().flat_map(listed).collect(),
        instead: far.map(Replacement::from).collect(),
        ..Manifest::new(said(&document, "name").map(str::to_owned))
    })
}

/// Where else packages are taken from: the line, the kind and the address of each.
fn repositories<'a>(document: &'a MarkedYaml) -> Vec<(u32, &'a str, &'a str)> {
    let Some(all) = document.get("repositories") else { return Vec::new() };
    let listed = all.data.as_sequence().into_iter().flatten();
    let all = listed.chain(rows(all).map(|(.., one)| one));
    all.filter_map(|one| {
        Some((one.span.start.line() as u32, said(one, "type")?, said(one, "url")?))
    })
    .collect()
}

/// What the table `value` has, in order: each key, its line and its value.
fn rows<'a>(value: &'a MarkedYaml) -> impl Iterator<Item = (&'a str, u32, &'a MarkedYaml<'a>)> {
    let rows = value.data.as_mapping().into_iter().flatten();
    rows.filter_map(|(key, value)| Some((key.data.as_str()?, key.span.start.line() as u32, value)))
}

/// The text called `key` in `value`.
fn said<'a>(value: &'a MarkedYaml, key: &str) -> Option<&'a str> {
    value.get(key)?.data.as_str()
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
