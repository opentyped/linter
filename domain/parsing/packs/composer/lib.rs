//! What a `composer.json` says: <https://getcomposer.org/doc/04-schema.md>.

use anyhow::Result;
use pack::{
    Dependency, Fit, Manifest, Pack, Purpose, Replacement, Source, Version, Workspace,
    json::{self, Value, said},
};

const TABLES: [(&str, Purpose); 2] =
    [("require", Purpose::Use), ("require-dev", Purpose::Development)];

/// Composer, as its manifests say.
struct Composer;

impl Pack for Composer {
    /// What the manifest that is `text` says.
    fn manifest(text: &str, _: &[String]) -> Result<Manifest> {
        let document = json::read(text)?;
        let listed = |(table, purpose): &(&str, Purpose)| {
            // PHP itself and its extensions are no packages: a package is `vendor/name`.
            let packages =
                json::get(&document, table).into_iter().flat_map(|all| json::rows(text, all));
            let packages = packages.filter(|(name, ..)| name.contains('/'));
            let one = |(name, line, how): (&str, u32, &Value)| Dependency {
                // Code names namespaces, whatever their package is called.
                called: None,
                version: Version::read(json::text(how)),
                source: Source::Together,
                ..Dependency::new(name, line).of(*purpose)
            };
            packages.map(one).collect::<Vec<_>>()
        };
        let repositories = repositories(text, &document);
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

    /// A package that is in a directory of `repositories` is taken from there, or not at all:
    /// <https://getcomposer.org/doc/articles/repository-priorities.md>.
    fn fits(_: Option<&str>, _: &str) -> Fit {
        Fit::Yes
    }
}

pack::module!(Composer);

/// Where else packages are taken from: the line, the kind and the address of each.
fn repositories<'a>(text: &'a str, document: &'a Value<'a>) -> Vec<(u32, &'a str, &'a str)> {
    let Some(all) = json::get(document, "repositories") else { return Vec::new() };
    let named = json::rows(text, all).map(|(.., one)| one);
    let all = json::items(all).chain(named).filter_map(|one| {
        let line = pack::line(text, one.as_object()?.range.start);
        Some((line, said(one, "type")?, said(one, "url")?))
    });
    all.collect()
}

#[cfg(test)]
mod tests {
    use anyhow::Result;
    use pack::Source;

    use pack::Pack as _;

    use super::Composer;

    #[test]
    fn says_what_is_a_package() -> Result<()> {
        let text = r#"{ "require": { "php": "^8", "ext-json": "*", "a/b": "1" },
            "repositories": [{ "type": "vcs", "url": "https://x.y/z" }, { "packagist.org": false }] }"#;
        let said = Composer::manifest(text, &[])?;
        assert_eq!((said.dependencies.len(), &*said.dependencies[0].package), (1, "a/b"));
        assert_eq!(said.instead[0].by.source, Source::Address("https://x.y/z".to_owned()));
        assert_eq!(said.instead.len(), 1);
        Ok(())
    }
}
