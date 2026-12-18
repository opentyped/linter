//! What a `pubspec.yaml` says: <https://dart.dev/tools/pub/pubspec>.

use anyhow::{Context as _, Result};
use pack::{
    Dependency, Fit, Layout, Line, Manifest, Members, Name, Pack, Pattern, Purpose, Replacement,
    Requirement, Source, Text, Version, Workspace,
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
                let line = Line::from(key.span.start.line() as u32);
                Some(dependency(key.data.as_str()?, line, how))
            });
            named.collect::<Vec<_>>()
        };
        let needs = |(table, purpose): &(&str, Purpose)| {
            let listed = listed(table).into_iter();
            listed.map(|one| Dependency { purpose: Some(*purpose), ..one }).collect::<Vec<_>>()
        };
        let together = document.get("workspace").and_then(|all| all.data.as_sequence());
        let together = together.into_iter().flatten().filter_map(|one| one.data.as_str());
        let together: Vec<Pattern> = together.map(|one| Pattern::Include(one.to_owned())).collect();
        let name = said(&document, "name");
        Ok(Manifest {
            called: name.map(called),
            version: Version::written(said(&document, "version")).unwrap_or_default(),
            workspace: (!together.is_empty()).then(|| Workspace::of(Members::of(together))),
            layout: Layout { roots: vec!["lib".into()], ..Layout::default() },
            dependencies: TABLES.iter().flat_map(needs).collect(),
            replacements: listed("dependency_overrides").into_iter().map(Replacement::of).collect(),
            ..Manifest::named(name.map(str::to_owned))
        })
    }

    /// One of the workspace is taken, or nothing is: <https://dart.dev/tools/pub/workspaces>.
    fn fits(_: Option<&str>, _: &str) -> Fit {
        Fit::Yes
    }
}

pack::guest!(Pub);

/// What code calls the package `name`.
fn called(name: &str) -> String {
    format!("package:{name}")
}

/// `name: ^1.0.0`, or `name: { git: … }`: <https://dart.dev/tools/pub/dependencies>.
fn dependency(name: &str, line: Line, how: &MarkedYaml) -> Dependency {
    let git = said(how, "git").or_else(|| said(how.get("git")?, "url"));
    let source = match (git, said(how, "path")) {
        (Some(address), _) => Source::Address(address.to_owned()),
        (_, Some(path)) => Source::Local(path.into()),
        _ => Source::Linked,
    };
    let requirement = Requirement::written(how.data.as_str().or_else(|| said(how, "version")));
    Dependency {
        called: Name::Own(called(name)),
        // None is whatever the SDK has, or anything.
        requirement: requirement.unwrap_or(Requirement::Unknown),
        source,
        ..Dependency::on(name, line)
    }
}

/// The text called `key` in `value`.
fn said<'a>(value: &'a MarkedYaml, key: &str) -> Option<&'a str> {
    value.get(key)?.data.as_str()
}

#[cfg(test)]
mod tests {
    use anyhow::Result;
    use pack::{Purpose, Requirement, Source, Text};

    use pack::Pack as _;

    use super::Pub;

    #[test]
    fn says_what_it_needs() -> Result<()> {
        let text = "name: app\nworkspace:\n  - in/a\ndependencies:\n  http: ^1.6.0\n  flutter:\n    sdk: flutter\n  near:\n    path: ../near\ndev_dependencies:\n  far:\n    git:\n      url: https://x.y/far\n";
        let said = Pub::manifest(&Text::from(text), &[])?;
        assert_eq!(said.called.as_deref(), Some("package:app"));
        let all = said.dependencies.iter();
        let all = all.map(|one| (&*one.package, &one.source, one.line));
        assert_eq!(
            all.collect::<Vec<_>>(),
            [
                ("http", &Source::Linked, 5),
                ("flutter", &Source::Linked, 6),
                ("near", &Source::Local("../near".to_owned()), 8),
                ("far", &Source::Address("https://x.y/far".to_owned()), 11),
            ]
        );
        assert_eq!(said.dependencies[1].requirement, Requirement::Unknown);
        assert_eq!(said.dependencies[3].purpose, Some(Purpose::Development));
        Ok(())
    }
}
