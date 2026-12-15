//! What a `pubspec.yaml` says: <https://dart.dev/tools/pub/pubspec>.

use anyhow::Result;
use document::Value;
use pack::{Dependency, Manifest, Purpose, Replacement, Source, Version, Workspace};

// linter:allow once -- each manager has tables of its own, and some share a name
const TABLES: [(&str, Purpose); 2] =
    [("dependencies", Purpose::Use), ("dev_dependencies", Purpose::Development)];

/// What the manifest that is `text` says.
fn read(text: &str, _: &[String]) -> Result<Manifest> {
    let document = Value::yaml(text)?;
    let listed = |table: &str| {
        let rows = document.rows(table).map(|(name, line, how)| dependency(name, line, how));
        rows.collect::<Vec<_>>()
    };
    let needs = |(table, purpose): &(&str, Purpose)| {
        listed(table).into_iter().map(|one| one.of(*purpose)).collect::<Vec<_>>()
    };
    let together: Vec<String> = document.texts("workspace").collect();
    let name = document.text_at("name");
    Ok(Manifest {
        called: name.map(called),
        version: Version::read(document.text_at("version")),
        workspace: Some(together).filter(|all| !all.is_empty()).map(Workspace::new),
        roots: vec!["lib".to_owned()],
        dependencies: TABLES.iter().flat_map(needs).collect(),
        ..Manifest::new(name.map(str::to_owned))
    }
    .replacing(listed("dependency_overrides").into_iter().map(Replacement::from)))
}

/// What code calls the package `name`.
fn called(name: &str) -> String {
    format!("package:{name}")
}

/// `name: ^1.0.0`, or `name: { git: … }`: <https://dart.dev/tools/pub/dependencies>.
fn dependency(name: &str, line: u32, how: &Value) -> Dependency {
    let git = how.text_at("git").or_else(|| how.text_at("git.url"));
    let source = match (git, how.text_at("path")) {
        (Some(address), _) => Source::Address(address.to_owned()),
        (_, Some(path)) => Source::Directory(path.to_owned()),
        _ => Source::Together,
    };
    Dependency {
        called: Some(called(name)),
        version: match Version::read(how.text().or_else(|| how.text_at("version"))) {
            // It is whatever the SDK has, or anything.
            Version::Unsaid => Version::Unknown,
            said => said,
        },
        source,
        ..Dependency::new(name, line)
    }
}

/// One of the workspace is taken, or nothing is: <https://dart.dev/tools/pub/workspaces>.
const fn fits(_: Option<&str>, _: &str) -> Option<bool> {
    Some(true)
}

pack::packager!(read, fits = fits);

#[cfg(test)]
mod tests {
    use anyhow::Result;
    use pack::{Purpose, Source, Version};

    use super::read;

    #[test]
    fn says_what_it_needs() -> Result<()> {
        let text = "name: app\nworkspace:\n  - in/a\ndependencies:\n  http: ^1.6.0\n  flutter:\n    sdk: flutter\n  near:\n    path: ../near\ndev_dependencies:\n  far:\n    git:\n      url: https://x.y/far\n";
        let said = read(text, &[])?;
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
