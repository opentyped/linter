//! What a `Cargo.toml` says: <https://doc.rust-lang.org/cargo/reference/manifest.html>.

use anyhow::Result;
use pack::{
    Dependency, Entry, Fit, Key, Layout, Members, Name, Offer, Offers, Pack, Package, Parent, Path,
    Pattern, Purpose, Replacement, Requirement, Source, Text, Version, Workspace,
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
    fn manifest(text: &Text, _: &[Text]) -> Result<Package> {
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
            let some = some.map(|one| Dependency { requirement: Requirement::Unknown, ..one });
            let all = listed(document, table).chain(some);
            all.map(|one| Dependency { purpose: Some(purpose(*of)), ..one }).collect::<Vec<_>>()
        });
        let name = text_at(&["package", "name"]).map(written);
        let library = text_at(&["lib", "name"]).map(str::to_owned);
        let workspace = document.at(&["workspace"]);
        let inherits = match text_at(&["package", "workspace"]) {
            Some(path) => Some(Parent::At { path: path.into(), name: None, version: None }),
            None if workspace.is_none() => Some(Parent::Nearest),
            None => None,
        };
        let version = match document.at(&["package", "version"]) {
            Some(version) => version
                .text()
                .map_or(Version::Unknown, |it| Version::written(Some(it)).unwrap_or_default()),
            None => Version::Said("0.0.0".to_owned()),
        };
        Ok(Package {
            // Code calls a package as its library, which is called as the package if not said.
            called: library.or_else(|| name.clone()),
            version,
            inherits,
            workspace: workspace.map(together),
            layout: layout(document),
            dependencies: dependencies.collect(),
            replacements: patched(document).collect(),
            ..Package::named(name)
        })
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
    let out = texts("exclude").flat_map(|path| [path.to_owned(), format!("{path}/**")]);
    let members = texts("members").map(|path| Pattern::Include(path.to_owned()));
    let patterns = std::iter::once(Pattern::Include("**".to_owned()));
    let patterns = patterns.chain(out.map(Pattern::Exclude)).chain(members);
    let offers = workspace.at(&[TABLES[0].0]).into_iter().flat_map(Item::entries);
    let offers = offers
        .map(|(key, how)| Offer { name: written(key.name), dependency: dependency(key, how) });
    Workspace { offers: Offers::Known(offers.collect()), ..Workspace::of(Members::of(patterns)) }
}

/// `[patch.crates-io]`, or of another place packages are taken from.
fn patched(document: Item) -> impl Iterator<Item = Replacement> {
    let registries = document.at(&["patch"]).into_iter().flat_map(Item::entries);
    registries.flat_map(|(registry, packages)| {
        let published = registry.name == "crates-io";
        packages.entries().map(move |(key, how)| Replacement {
            // One of another place is not told from the rest by its name.
            version: if published { Version::Unsaid } else { Version::Unknown },
            when_fits: true,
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
fn layout(document: Item) -> Layout {
    let mut roots = vec!["src".to_owned()];
    let programs = document.at(&["bin"]).into_iter().flat_map(Item::items);
    let starts = document.at(&["lib"]).into_iter().chain(programs);
    for path in starts.filter_map(|it| it.at(&["path"])?.text()) {
        let root = path.rsplit_once('/').map_or("", |(root, _)| root).to_owned();
        roots.extend(Some(root).filter(|root| !roots.contains(root)));
    }
    let library = document.at(&["lib", "path"]).and_then(Item::text).into_iter();
    let entry = |path: &str| Entry { name: String::new(), path: path.into() };
    Layout {
        roots: roots.into_iter().map(Path::from).collect(),
        programs: vec!["src/bin".into()],
        entries: library.map(entry).collect(),
    }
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
        (_, Some(path)) => Source::Local(path.into()),
        _ => Source::Registry,
    };
    let other = said("package");
    Dependency {
        called: match other {
            Some(_) => Name::Given(written(key.name)),
            None => Name::Own(written(key.name)),
        },
        requirement: match Requirement::written(how.text().or_else(|| said("version"))) {
            // Any: only what is inherited has it from above.
            None if !inherits => Requirement::Unknown,
            // One of another registry is another package.
            _ if said("registry").is_some() => Requirement::Unknown,
            requirement => requirement.unwrap_or_default(),
        },
        source,
        optional: how.at(&["optional"]).and_then(Item::boolean) == Some(true),
        // As it is published, and named in a spec; code calls it as `called` says.
        ..Dependency::on(other.unwrap_or(key.name), key.line)
    }
}

#[cfg(test)]
mod tests {
    use anyhow::{Context as _, Result};
    use pack::{Name, Offers, Parent, Purpose, Requirement, Source, Text};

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
        assert_eq!(said.layout.roots.len(), 2);
        assert_eq!(said.layout.entries[0].path, "lib/lib.rs".into());
        assert_eq!(said.inherits, Some(Parent::Nearest));
        let all = said.dependencies.iter().chain(said.replacements.iter().map(|one| &one.by));
        let find = |name: &str| {
            let called = |one: &&pack::Dependency| match &one.called {
                Name::Own(it) | Name::Given(it) => it == name,
                Name::Namespaced => false,
            };
            all.clone().find(called)
        };
        assert!(
            find("serde").is_some_and(|one| one.source == Source::Inherited("serde".to_owned()))
        );
        assert!(find("web").is_some_and(|one| one.package == "ureq"
            && one.called == Name::Given("web".to_owned())
            && one.line == 9));
        assert!(find("near").is_some_and(|one| one.source == Source::Local("../near".to_owned())));
        let far = find("far").context("no `far`")?;
        assert_eq!(
            (&far.requirement, far.purpose),
            (&Requirement::Unknown, Some(Purpose::Development))
        );
        assert!(find("log").is_some());
        Ok(())
    }

    #[test]
    fn shares_what_a_workspace_has() -> Result<()> {
        let said = Cargo::manifest(&Text::from("[workspace.dependencies]\nserde = \"1\""), &[])?;
        let shared = said.workspace.context("is no workspace")?;
        let Offers::Known(offers) = shared.offers else { anyhow::bail!("offers more") };
        assert_eq!(offers[0].dependency.requirement, Requirement::Said("1".to_owned()));
        assert_eq!(said.inherits, None);
        Ok(())
    }
}
