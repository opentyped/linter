//! What a `Cargo.toml` says: <https://doc.rust-lang.org/cargo/reference/manifest.html>.

use anyhow::Result;
use pack::{
    Dependency, Entry, Fit, Key, Manifest, Offer, Pack, Parent, Place, Purpose, Reach, Replacement,
    Source, Text, Version, Workspace,
    toml::{Item, Root},
};
use semver::{Version as Exact, VersionReq};

/// The tables that list what a package needs, at the top or for one target.
const TABLES: [(&str, Purpose); 3] = [
    ("dependencies", Purpose::Use),
    ("build-dependencies", Purpose::Build),
    ("dev-dependencies", Purpose::Development),
];

/// Cargo, as its manifests say.
struct Cargo;

impl Pack for Cargo {
    /// What the manifest that is `text` says.
    fn manifest(text: &Text, _: &[Text]) -> Result<Manifest> {
        let document = Root::read(text)?;
        let document = document.item();
        let text_at = |steps: &[&str]| document.at(steps).and_then(Item::text);
        // What a macro needs is run when others are built, and is in none of them.
        let is_macro = document.at(&["lib", "proc-macro"]).and_then(Item::boolean) == Some(true);
        let purpose = |purpose: Purpose| match purpose {
            Purpose::Use if is_macro => Purpose::Build,
            purpose => purpose,
        };
        let dependencies = TABLES.iter().flat_map(|(table, of)| {
            let targets = document.at(&["target"]).into_iter().flat_map(Item::entries);
            // Which it is of two that differ is for who builds it.
            let some = targets.flat_map(|(_, target)| listed(target, table));
            let some = some.map(|one| Dependency { version: Version::Unknown, ..one });
            let all = listed(document, table).chain(some);
            all.map(|one| one.of(purpose(*of))).collect::<Vec<_>>()
        });
        let name = text_at(&["package", "name"]).map(written);
        let library = text_at(&["lib", "name"]).map(str::to_owned);
        let (roots, entries) = roots(document);
        let workspace = document.at(&["workspace"]);
        let parent = match text_at(&["package", "workspace"]) {
            Some(path) => Parent::At(Place { path: path.to_owned(), name: None, version: None }),
            None if workspace.is_none() => Parent::Nearest,
            None => Parent::None,
        };
        Ok(Manifest {
            // Code calls a package as its library, which is called as the package if not said.
            called: library.or_else(|| name.clone()),
            parent,
            workspace: workspace.map(together),
            roots,
            programs: vec!["src/bin".to_owned()],
            entries,
            dependencies: dependencies.collect(),
            reach: Reach::Needed,
            version: match document.at(&["package", "version"]) {
                Some(version) => {
                    version.text().map_or(Version::Unknown, |it| Version::Is(it.to_owned()))
                }
                None => Version::Is("0.0.0".to_owned()),
            },
            ..Manifest::new(name)
        }
        .replacing(patched(document)))
    }

    /// <https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html>
    fn fits(version: Option<&str>, range: &str) -> Fit {
        match (VersionReq::parse(range), version.map(Exact::parse)) {
            (Ok(range), Some(Ok(version))) => range.matches(&version).into(),
            _ => Fit::Unknown,
        }
    }
}

pack::module!(Cargo);

/// What `[workspace]` says: all that is below, but what is left out, unless it is named.
fn together(workspace: Item) -> Workspace {
    let texts = |key| workspace.at(&[key]).into_iter().flat_map(Item::texts);
    let out = texts("exclude").flat_map(|path| [format!("!{path}"), format!("!{path}/**")]);
    let members = texts("members").map(str::to_owned);
    let packages = std::iter::once("**".to_owned()).chain(out).chain(members);
    let offers = listed(workspace, TABLES[0].0);
    let offers = offers.map(|what| Offer { name: what.called.clone().unwrap_or_default(), what });
    Workspace { offers: offers.collect(), ..Workspace::new(packages) }
}

/// `[patch.crates-io]`, or of another place packages are taken from.
fn patched(document: Item) -> impl Iterator<Item = Replacement> {
    let registries = document.at(&["patch"]).into_iter().flat_map(Item::entries);
    registries.flat_map(|(registry, packages)| {
        let published = registry.name == "crates-io";
        packages.entries().map(move |(key, how)| Replacement {
            // One of another place is not told from the rest by its name.
            of: if published { Version::Unsaid } else { Version::Unknown },
            fitting: true,
            by: dependency(key, how),
        })
    })
}

/// `-` and `_` are one to Cargo, and only `_` can be in code.
fn written(name: &str) -> String {
    name.replace('-', "_")
}

/// `src`, and wherever else a library or program is said to start; the library's file, when it
/// is said.
fn roots(document: Item) -> (Vec<String>, Vec<Entry>) {
    let mut roots = vec!["src".to_owned()];
    let programs = document.at(&["bin"]).into_iter().flat_map(Item::items);
    let starts = document.at(&["lib"]).into_iter().chain(programs);
    for path in starts.filter_map(|it| it.at(&["path"])?.text()) {
        let root = path.rsplit_once('/').map_or("", |(root, _)| root).to_owned();
        roots.extend(Some(root).filter(|root| !roots.contains(root)));
    }
    let library = document.at(&["lib", "path"]).and_then(Item::text).into_iter();
    let entry = |path: &str| Entry { name: String::new(), path: path.to_owned() };
    (roots, library.map(entry).collect())
}

/// What the table called `table` in `value` says is needed.
fn listed<'a>(value: Item<'a>, table: &str) -> impl Iterator<Item = Dependency> + use<'a> {
    let rows = value.at(&[table]).into_iter().flat_map(Item::entries);
    rows.map(|(key, how)| dependency(key, how))
}

/// `name = "1"`, or `name = { package = "other", version = "1", git = "…" }`.
fn dependency(key: Key, how: Item) -> Dependency {
    let said = |name: &str| how.at(&[name]).and_then(Item::text);
    let inherits = how.at(&["workspace"]).and_then(Item::boolean) == Some(true);
    let source = match (said("git"), said("path")) {
        _ if inherits => Source::Inherited(written(key.name)),
        (Some(address), _) => Source::Address(address.to_owned()),
        (_, Some(path)) => Source::Directory(path.to_owned()),
        _ => Source::Registry,
    };
    let other = said("package");
    Dependency {
        called: Some(written(key.name)),
        renamed: other.is_some(),
        version: match Version::read(how.text().or_else(|| said("version"))) {
            // Any: only what is inherited has it from above.
            Version::Unsaid if !inherits => Version::Unknown,
            // One of another registry is another package.
            _ if said("registry").is_some() => Version::Unknown,
            said => said,
        },
        source,
        optional: how.at(&["optional"]).and_then(Item::boolean) == Some(true),
        // As it is published, and named in a spec; code calls it as `called` says.
        ..Dependency::new(other.unwrap_or(key.name), key.line.into())
    }
}

#[cfg(test)]
mod tests {
    use anyhow::{Context as _, Result};
    use pack::{Parent, Purpose, Source, Text, Version};

    use pack::Pack as _;

    use super::Cargo;

    const TEXT: &str = r#"
        [package]
        name = "my-app"
        [lib]
        name = "mine"
        path = "lib/lib.rs"
        [dependencies]
        serde.workspace = true
        web = { package = "ureq", version = "3" }
        near = { path = "../near" }
        [target.'cfg(unix)'.dev-dependencies]
        far = { git = "https://x.y/far" }
        [patch.crates-io]
        log = { path = "../log" }
    "#;

    #[test]
    fn says_what_it_needs() -> Result<()> {
        let said = Cargo::manifest(&Text::from(TEXT), &[])?;
        assert_eq!((said.name.as_deref(), said.called.as_deref()), (Some("my_app"), Some("mine")));
        assert_eq!((said.roots.len(), &*said.entries[0].path), (2, "lib/lib.rs"));
        assert!(matches!(said.parent, Parent::Nearest));
        let all = said.dependencies.iter().chain(said.instead.iter().map(|one| &one.by));
        let find = |called: &str| all.clone().find(|one| one.called.as_deref() == Some(called));
        assert!(
            find("serde").is_some_and(|one| one.source == Source::Inherited("serde".to_owned()))
        );
        assert!(
            find("web").is_some_and(|one| one.package == "ureq" && one.renamed && one.line == 9)
        );
        assert!(find("near").is_some_and(|one| one.source == Source::Directory("../near".into())));
        let far = find("far").context("no `far`")?;
        assert_eq!((&far.version, far.purpose), (&Version::Unknown, Some(Purpose::Development)));
        assert!(find("log").is_some());
        Ok(())
    }

    #[test]
    fn shares_what_a_workspace_has() -> Result<()> {
        let said = Cargo::manifest(&Text::from("[workspace.dependencies]\nserde = \"1\""), &[])?;
        let shared = said.workspace.context("is no workspace")?;
        assert_eq!(shared.offers[0].what.version, Version::Is("1".to_owned()));
        assert!(matches!(said.parent, Parent::None));
        Ok(())
    }
}
