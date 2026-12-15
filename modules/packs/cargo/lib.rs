//! What a `Cargo.toml` says: <https://doc.rust-lang.org/cargo/reference/manifest.html>.

use anyhow::Result;
use document::Value;
use pack::{
    Dependency, Entry, Manifest, Offer, Parent, Place, Purpose, Reach, Replacement, Source,
    Version, Workspace,
};
use semver::{Version as Exact, VersionReq};

/// The tables that list what a package needs, at the top or for one target.
const TABLES: [(&str, Purpose); 3] = [
    ("dependencies", Purpose::Use),
    ("build-dependencies", Purpose::Build),
    ("dev-dependencies", Purpose::Development),
];

/// What the manifest that is `text` says.
fn read(text: &str, _: &[String]) -> Result<Manifest> {
    let document = Value::toml(text)?;
    // What a macro needs is run when others are built, and is in none of them.
    let is_macro = document.flag_at("lib.proc-macro") == Some(true);
    let purpose = |purpose: Purpose| match purpose {
        Purpose::Use if is_macro => Purpose::Build,
        purpose => purpose,
    };
    let dependencies = TABLES.iter().flat_map(|(table, of)| {
        let somewhere = format!("target.*.{table}");
        // Which it is of two that differ is for who builds it.
        let some = listed(&document, &somewhere)
            .map(|one| Dependency { version: Version::Unknown, ..one });
        let all = listed(&document, table).chain(some);
        all.map(|one| one.of(purpose(*of))).collect::<Vec<_>>()
    });
    let name = document.text_at("package.name").map(written);
    let library = document.text_at("lib.name").map(str::to_owned);
    let (roots, entries) = roots(&document);
    let workspace = document.at("workspace");
    let parent = match document.text_at("package.workspace") {
        Some(path) => Parent::At(Place { path: path.to_owned(), name: None, version: None }),
        None if workspace.is_empty() => Parent::Nearest,
        None => Parent::None,
    };
    Ok(Manifest {
        // Code calls a package as its library, which is called as the package if not said.
        called: library.or_else(|| name.clone()),
        parent,
        workspace: workspace.first().map(|workspace| together(workspace)),
        roots,
        programs: vec!["src/bin".to_owned()],
        entries,
        dependencies: dependencies.collect(),
        reach: Reach::Needed,
        version: match document.at("package.version").first() {
            Some(Value::Text(version)) => Version::Is(version.clone()),
            Some(_) => Version::Unknown,
            None => Version::Is("0.0.0".to_owned()),
        },
        ..Manifest::new(name)
    }
    .replacing(patched(&document)))
}

/// What `[workspace]` says: all that is below, but what is left out, unless it is named.
fn together(workspace: &Value) -> Workspace {
    let out = workspace.texts("exclude");
    let out = out.flat_map(|path| [format!("!{path}"), format!("!{path}/**")]);
    let packages = std::iter::once("**".to_owned()).chain(out).chain(workspace.texts("members"));
    let offers = listed(workspace, TABLES[0].0);
    let offers = offers.map(|what| Offer { name: what.called.clone().unwrap_or_default(), what });
    Workspace { offers: offers.collect(), ..Workspace::new(packages) }
}

/// `[patch.crates-io]`, or of another place packages are taken from.
fn patched(document: &Value) -> impl Iterator<Item = Replacement> {
    document.rows("patch").flat_map(|(registry, _, packages)| {
        let published = registry == "crates-io";
        packages.own().map(move |(name, line, how)| Replacement {
            // One of another place is not told from the rest by its name.
            of: if published { Version::Unsaid } else { Version::Unknown },
            fitting: true,
            by: dependency(name, line, how),
        })
    })
}

/// `-` and `_` are one to Cargo, and only `_` can be in code.
fn written(name: &str) -> String {
    name.replace('-', "_")
}

/// `src`, and wherever else a library or program is said to start; the library's file, when it
/// is said.
fn roots(document: &Value) -> (Vec<String>, Vec<Entry>) {
    let mut roots = vec!["src".to_owned()];
    let programs = document.items("bin").map(|(_, program)| program);
    for path in document.at("lib").into_iter().chain(programs).filter_map(|it| it.text_at("path")) {
        let root = path.rsplit_once('/').map_or("", |(root, _)| root).to_owned();
        roots.extend(Some(root).filter(|root| !roots.contains(root)));
    }
    let library = document.text_at("lib.path").into_iter();
    let entry = |path: &str| Entry { name: String::new(), path: path.to_owned() };
    (roots, library.map(entry).collect())
}

/// What the table at `keys` in `document` says is needed.
fn listed(document: &Value, keys: &str) -> impl Iterator<Item = Dependency> {
    document.rows(keys).map(|(name, line, how)| dependency(name, line, how))
}

/// `name = "1"`, or `name = { package = "other", version = "1", git = "…" }`.
fn dependency(name: &str, line: u32, how: &Value) -> Dependency {
    let inherits = how.flag_at("workspace") == Some(true);
    let source = match (how.text_at("git"), how.text_at("path")) {
        _ if inherits => Source::Inherited(written(name)),
        (Some(address), _) => Source::Address(address.to_owned()),
        (_, Some(path)) => Source::Directory(path.to_owned()),
        _ => Source::Registry,
    };
    let other = how.text_at("package");
    Dependency {
        called: Some(written(name)),
        renamed: other.is_some(),
        version: match Version::read(how.text().or_else(|| how.text_at("version"))) {
            // Any: only what is inherited has it from above.
            Version::Unsaid if !inherits => Version::Unknown,
            // One of another registry is another package.
            _ if how.text_at("registry").is_some() => Version::Unknown,
            said => said,
        },
        source,
        ..Dependency::new(&written(other.unwrap_or(name)), line)
    }
}

/// <https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html>
fn fits(version: Option<&str>, needed: &str) -> Option<bool> {
    let needed = VersionReq::parse(needed).ok()?;
    Some(needed.matches(&Exact::parse(version?).ok()?))
}

pack::packager!(read, fits = fits);

#[cfg(test)]
mod tests {
    use anyhow::{Context as _, Result};
    use pack::{Parent, Purpose, Source, Version};

    use super::read;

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
        let said = read(TEXT, &[])?;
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
        let said = read("[workspace.dependencies]\nserde = \"1\"", &[])?;
        let shared = said.workspace.context("is no workspace")?;
        assert_eq!(shared.offers[0].what.version, Version::Is("1".to_owned()));
        assert!(matches!(said.parent, Parent::None));
        Ok(())
    }
}
