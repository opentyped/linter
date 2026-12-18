//! What a `composer.json` says: <https://getcomposer.org/doc/04-schema.md>.

use anyhow::Result;
use pack::{
    Dependency, Fit, Key, Line, Manifest, Members, Name, Pack, Pattern, Purpose, Replacement,
    Requirement, Source, Text, Version, Workspace,
    json::{Document, Value},
};

const TABLES: [(&str, Purpose); 2] =
    [("require", Purpose::Use), ("require-dev", Purpose::Development)];

/// Composer, as its manifests say.
struct Composer;

impl Pack for Composer {
    /// What the manifest that is `text` says.
    fn manifest(text: &Text, _: &[Text]) -> Result<Manifest> {
        let document = Document::strict(text)?;
        let document = document.root();
        let listed = |(table, purpose): &(&str, Purpose)| {
            // PHP itself and its extensions are no packages: a package is `vendor/name`.
            let packages = document.at(table).into_iter().flat_map(Value::entries);
            let packages = packages.filter(|(key, _)| key.name.contains('/'));
            let one = |(key, how): (Key, Value)| Dependency {
                // Code names namespaces, whatever their package is called.
                called: Name::Namespaced,
                requirement: Requirement::written(how.text()).unwrap_or_default(),
                purpose: Some(*purpose),
                source: Source::Linked,
                ..Dependency::on(key.name, key.line)
            };
            packages.map(one).collect::<Vec<_>>()
        };
        let repositories = repositories(document);
        let local = repositories.iter().filter(|(_, kind, _)| *kind == "path");
        // One of another registry is as published as any.
        let far = repositories.iter().filter(|(_, kind, _)| !matches!(*kind, "path" | "composer"));
        let far = far.map(|(line, _, url)| Dependency {
            called: Name::Namespaced,
            source: Source::Address((*url).to_owned()),
            ..Dependency::on(url, *line)
        });
        let members = Members::of(local.map(|(.., url)| Pattern::written(url)));
        Ok(Manifest {
            called: None,
            version: Version::written(document.at("version").and_then(Value::text))
                .unwrap_or_default(),
            workspace: Some(Workspace::of(members)),
            dependencies: TABLES.iter().flat_map(listed).collect(),
            replacements: far.map(Replacement::of).collect(),
            ..Manifest::named(document.at("name").and_then(Value::text).map(str::to_owned))
        })
    }

    /// A package that is in a directory of `repositories` is taken from there, or not at all:
    /// <https://getcomposer.org/doc/articles/repository-priorities.md>.
    fn fits(_: Option<&str>, _: &str) -> Fit {
        Fit::Yes
    }
}

pack::guest!(Composer);

/// Where else packages are taken from: the line, the kind and the address of each.
fn repositories(document: Value<'_>) -> Vec<(Line, &str, &str)> {
    let Some(all) = document.at("repositories") else { return Vec::new() };
    let named = all.entries().map(|(_, one)| one);
    let all = all
        .items()
        .chain(named)
        .filter_map(|one| Some((one.line(), one.at("type")?.text()?, one.at("url")?.text()?)));
    all.collect()
}

#[cfg(test)]
mod tests {
    use anyhow::Result;
    use pack::{Source, Text};

    use pack::Pack as _;

    use super::Composer;

    #[test]
    fn says_what_is_a_package() -> Result<()> {
        let text = r#"{ "require": { "php": "^8", "ext-json": "*", "a/b": "1" },
            "repositories": [{ "type": "vcs", "url": "https://x.y/z" }, { "packagist.org": false }] }"#;
        let said = Composer::manifest(&Text::from(text), &[])?;
        assert_eq!((said.dependencies.len(), &*said.dependencies[0].package), (1, "a/b"));
        let far = Source::Address("https://x.y/z".to_owned());
        assert_eq!(said.replacements.iter().map(|one| &one.by.source).collect::<Vec<_>>(), [&far]);
        Ok(())
    }
}
