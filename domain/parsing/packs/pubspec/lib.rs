//! What a `pubspec.yaml` says: <https://dart.dev/tools/pub/pubspec>.

use anyhow::{Context as _, Result};
use pack::{
    Dependency, Fit, Manifest, Pack, Purpose, Replacement, Source, Text, Version, Workspace,
};
use saphyr::{LoadableYamlNode as _, MarkedYaml, SafelyIndex as _};

// linter:allow once -- each manager has tables of its own, and some share a name
const TABLES: [(&str, Purpose); 2] =
    [("dependencies", Purpose::Use), ("dev_dependencies", Purpose::Development)];

/// Dart's pub, as `pubspec.yaml` says.
struct Pub;

impl Pack for Pub {
    /// What the manifest that is `text` says.
    fn manifest(text: &Text, _: &[Text]) -> Result<Manifest> {
        let document = MarkedYaml::load_from_str(text.content())?
            .into_iter()
            .next()
            .context("an empty pubspec.yaml")?;
        let listed = |table: &str| {
            let rows =
                document.get(table).and_then(|table| table.data.as_mapping()).into_iter().flatten();
            let named = rows.filter_map(|(key, how)| {
                Some(dependency(key.data.as_str()?, key.span.start.line() as u32, how))
            });
            named.collect::<Vec<_>>()
        };
        let needs = |(table, purpose): &(&str, Purpose)| {
            listed(table).into_iter().map(|one| one.of(*purpose)).collect::<Vec<_>>()
        };
        let together = document.get("workspace").and_then(|all| all.data.as_sequence());
        let together = together.into_iter().flatten().filter_map(|one| one.data.as_str());
        let together: Vec<String> = together.map(str::to_owned).collect();
        let name = said(&document, "name");
        Ok(Manifest {
            called: name.map(called),
            version: Version::read(said(&document, "version")),
            workspace: Some(together).filter(|all| !all.is_empty()).map(Workspace::new),
            roots: vec!["lib".to_owned()],
            dependencies: TABLES.iter().flat_map(needs).collect(),
            ..Manifest::new(name.map(str::to_owned))
        }
        .replacing(listed("dependency_overrides").into_iter().map(Replacement::from)))
    }

    /// One of the workspace is taken, or nothing is: <https://dart.dev/tools/pub/workspaces>.
    fn fits(_: Option<&str>, _: &str) -> Fit {
        Fit::Yes
    }
}

pack::module!(Pub);

/// What code calls the package `name`.
fn called(name: &str) -> String {
    format!("package:{name}")
}

/// `name: ^1.0.0`, or `name: { git: … }`: <https://dart.dev/tools/pub/dependencies>.
fn dependency(name: &str, line: u32, how: &MarkedYaml) -> Dependency {
    let git = said(how, "git").or_else(|| said(how.get("git")?, "url"));
    let source = match (git, said(how, "path")) {
        (Some(address), _) => Source::Address(address.to_owned()),
        (_, Some(path)) => Source::Directory(path.to_owned()),
        _ => Source::Together,
    };
    Dependency {
        called: Some(called(name)),
        version: match Version::read(how.data.as_str().or_else(|| said(how, "version"))) {
            // It is whatever the SDK has, or anything.
            Version::Unsaid => Version::Unknown,
            said => said,
        },
        source,
        ..Dependency::new(name, line)
    }
}

/// The text called `key` in `value`.
fn said<'a>(value: &'a MarkedYaml, key: &str) -> Option<&'a str> {
    value.get(key)?.data.as_str()
}

#[cfg(test)]
mod tests {
    use anyhow::Result;
    use pack::{Purpose, Source, Text, Version};

    use pack::Pack as _;

    use super::Pub;

    #[test]
    fn says_what_it_needs() -> Result<()> {
        let text = "name: app\nworkspace:\n  - in/a\ndependencies:\n  http: ^1.6.0\n  flutter:\n    sdk: flutter\n  near:\n    path: ../near\ndev_dependencies:\n  far:\n    git:\n      url: https://x.y/far\n";
        let said = Pub::manifest(&Text::from(text), &[])?;
        assert_eq!(said.called.as_deref(), Some("package:app"));
        let all = said.dependencies.iter().map(|one| (&*one.package, &one.source, one.line));
        assert_eq!(
            all.collect::<Vec<_>>(),
            [
                ("http", &Source::Together, 5),
                ("flutter", &Source::Together, 6),
                ("near", &Source::Directory("../near".to_owned()), 8),
                ("far", &Source::Address("https://x.y/far".to_owned()), 11),
            ]
        );
        assert_eq!(said.dependencies[1].version, Version::Unknown);
        assert_eq!(said.dependencies[3].purpose, Some(Purpose::Development));
        Ok(())
    }
}
