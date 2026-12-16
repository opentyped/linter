//! What a `Cargo.toml` says: <https://doc.rust-lang.org/cargo/reference/manifest.html>.

use anyhow::Result;
use pack::{
    Dependency, Entry, Manifest, Offer, Parent, Place, Purpose, Reach, Replacement, Source,
    Version, Workspace,
};
use semver::{Version as Exact, VersionReq};
use toml::{
    Spanned,
    de::{DeTable, DeValue},
};

/// The tables that list what a package needs, at the top or for one target.
const TABLES: [(&str, Purpose); 3] = [
    ("dependencies", Purpose::Use),
    ("build-dependencies", Purpose::Build),
    ("dev-dependencies", Purpose::Development),
];

/// What the manifest that is `text` says.
fn read(text: &str, _: &[String]) -> Result<Manifest> {
    let document = DeValue::Table(DeTable::parse(text)?.into_inner());
    // What a macro needs is run when others are built, and is in none of them.
    let is_macro = at(&document, "lib.proc-macro").and_then(DeValue::as_bool) == Some(true);
    let purpose = |purpose: Purpose| match purpose {
        Purpose::Use if is_macro => Purpose::Build,
        purpose => purpose,
    };
    let dependencies = TABLES.iter().flat_map(|(table, of)| {
        let targets = at(&document, "target").into_iter().flat_map(|all| rows(text, all));
        // Which it is of two that differ is for who builds it.
        let some = targets.flat_map(|(.., target)| listed(text, target, table));
        let some = some.map(|one| Dependency { version: Version::Unknown, ..one });
        let all = listed(text, &document, table).chain(some);
        all.map(|one| one.of(purpose(*of))).collect::<Vec<_>>()
    });
    let name = said(&document, "package.name").map(written);
    let library = said(&document, "lib.name").map(str::to_owned);
    let (roots, entries) = roots(&document);
    let workspace = at(&document, "workspace");
    let parent = match said(&document, "package.workspace") {
        Some(path) => Parent::At(Place { path: path.to_owned(), name: None, version: None }),
        None if workspace.is_none() => Parent::Nearest,
        None => Parent::None,
    };
    Ok(Manifest {
        // Code calls a package as its library, which is called as the package if not said.
        called: library.or_else(|| name.clone()),
        parent,
        workspace: workspace.map(|workspace| together(text, workspace)),
        roots,
        programs: vec!["src/bin".to_owned()],
        entries,
        dependencies: dependencies.collect(),
        reach: Reach::Needed,
        version: match at(&document, "package.version") {
            Some(DeValue::String(version)) => Version::Is(version.to_string()),
            Some(_) => Version::Unknown,
            None => Version::Is("0.0.0".to_owned()),
        },
        ..Manifest::new(name)
    }
    .replacing(patched(text, &document)))
}

/// What `[workspace]` says: all that is below, but what is left out, unless it is named.
fn together(text: &str, workspace: &DeValue) -> Workspace {
    let out = texts(workspace, "exclude");
    let out = out.flat_map(|path| [format!("!{path}"), format!("!{path}/**")]);
    let packages = std::iter::once("**".to_owned()).chain(out).chain(texts(workspace, "members"));
    let offers = listed(text, workspace, TABLES[0].0);
    let offers = offers.map(|what| Offer { name: what.called.clone().unwrap_or_default(), what });
    Workspace { offers: offers.collect(), ..Workspace::new(packages) }
}

/// `[patch.crates-io]`, or of another place packages are taken from.
fn patched<'a>(
    text: &'a str,
    document: &'a DeValue<'a>,
) -> impl Iterator<Item = Replacement> + use<'a> {
    let registries = at(document, "patch").into_iter().flat_map(move |all| rows(text, all));
    registries.flat_map(move |(registry, _, packages)| {
        let published = registry == "crates-io";
        rows(text, packages).map(move |(name, line, how)| Replacement {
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
fn roots(document: &DeValue) -> (Vec<String>, Vec<Entry>) {
    let mut roots = vec!["src".to_owned()];
    let programs = at(document, "bin").and_then(DeValue::as_array).into_iter().flatten();
    let programs = programs.map(Spanned::get_ref);
    for path in at(document, "lib").into_iter().chain(programs).filter_map(|it| said(it, "path")) {
        let root = path.rsplit_once('/').map_or("", |(root, _)| root).to_owned();
        roots.extend(Some(root).filter(|root| !roots.contains(root)));
    }
    let library = said(document, "lib.path").into_iter();
    let entry = |path: &str| Entry { name: String::new(), path: path.to_owned() };
    (roots, library.map(entry).collect())
}

/// What the table called `table` in `value` says is needed.
fn listed<'a>(
    text: &'a str,
    value: &'a DeValue<'a>,
    table: &str,
) -> impl Iterator<Item = Dependency> + use<'a> {
    let rows = at(value, table).into_iter().flat_map(move |table| rows(text, table));
    rows.map(|(name, line, how)| dependency(name, line, how))
}

/// What is at `keys`, joined by `.`, in `value`.
fn at<'a>(value: &'a DeValue<'a>, keys: &str) -> Option<&'a DeValue<'a>> {
    keys.split('.').try_fold(value, |value, key| Some(value.get(key)?.get_ref()))
}

/// The text there.
fn said<'a>(value: &'a DeValue<'a>, keys: &str) -> Option<&'a str> {
    at(value, keys)?.as_str()
}

/// What the table `value` has, each key with its line in `text`.
fn rows<'a>(
    text: &'a str,
    value: &'a DeValue<'a>,
) -> impl Iterator<Item = (&'a str, u32, &'a DeValue<'a>)> {
    let rows = value.as_table().into_iter().flatten();
    rows.map(|(key, value)| (&**key.get_ref(), pack::line(text, key.span().start), value.get_ref()))
}

/// The texts in the list at `keys` in `value`.
fn texts<'a>(value: &'a DeValue<'a>, keys: &str) -> impl Iterator<Item = String> + use<'a> {
    let list = at(value, keys).and_then(DeValue::as_array).into_iter().flatten();
    list.filter_map(|one| Some(one.get_ref().as_str()?.to_owned()))
}

/// `name = "1"`, or `name = { package = "other", version = "1", git = "…" }`.
fn dependency(name: &str, line: u32, how: &DeValue) -> Dependency {
    let inherits = at(how, "workspace").and_then(DeValue::as_bool) == Some(true);
    let source = match (said(how, "git"), said(how, "path")) {
        _ if inherits => Source::Inherited(written(name)),
        (Some(address), _) => Source::Address(address.to_owned()),
        (_, Some(path)) => Source::Directory(path.to_owned()),
        _ => Source::Registry,
    };
    let other = said(how, "package");
    Dependency {
        called: Some(written(name)),
        renamed: other.is_some(),
        version: match Version::read(how.as_str().or_else(|| said(how, "version"))) {
            // Any: only what is inherited has it from above.
            Version::Unsaid if !inherits => Version::Unknown,
            // One of another registry is another package.
            _ if said(how, "registry").is_some() => Version::Unknown,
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
