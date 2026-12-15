//! What a `package.json` says: <https://docs.npmjs.com/cli/configuring-npm/package-json>, and
//! what pnpm and Yarn add to how a dependency is written.

mod aliases;

use aliases::aliases;
use anyhow::Result;
use nodejs_semver::{Range, Version as Exact};
use pack::{
    Dependency, Entry, Manifest, Offer, Parent, Purpose, Reach, Replacement, Source, Version,
    Workspace,
    json::{self, Value, said},
};
use saphyr::{LoadableYamlNode as _, MarkedYaml, SafelyIndex as _};

// linter:allow once -- each manager has tables of its own, and some share a name
const TABLES: [(&str, Purpose); 4] = [
    ("dependencies", Purpose::Use),
    ("optionalDependencies", Purpose::Use),
    ("peerDependencies", Purpose::Peer),
    ("devDependencies", Purpose::Development),
];

/// What the manifest that is `text` says.
fn read(text: &str, _: &[String]) -> Result<Manifest> {
    let document = json::read(text)?;
    let listed = |table: &str| {
        let rows = json::get(&document, table).into_iter().flat_map(|all| json::rows(text, all));
        // What is not text is for what one of them needs: it has some of its own.
        let said =
            rows.filter_map(|(name, line, how)| Some(dependency(name, line, json::text(how)?)));
        said.collect::<Vec<_>>()
    };
    let needs = |(table, purpose): &(&str, Purpose)| {
        listed(table).into_iter().map(|one| one.of(*purpose)).collect::<Vec<_>>()
    };
    let root = json::get(&document, "workspaces");
    // A list of them, or an object that has it.
    let packages = root.into_iter().chain(root.and_then(|root| json::get(root, "packages")));
    let packages = packages.flat_map(json::items).filter_map(json::text).map(str::to_owned);
    Ok(Manifest {
        roots: vec![String::new()],
        entries: entries(text, &document),
        dependencies: TABLES.iter().flat_map(needs).collect(),
        version: Version::read(said(&document, "version")),
        // Bun has its catalogs here; those of others are elsewhere.
        workspace: root.map(|root| Workspace {
            offers: offers(text, &document).chain(offers(text, root)).collect(),
            whole: false,
            ..Workspace::new(packages)
        }),
        parent: Parent::Nearest,
        // Node looks in every `node_modules` above.
        reach: Reach::Around,
        ..Manifest::new(said(&document, "name").map(str::to_owned))
    }
    .replacing(instead(text, &document)))
}

/// What is taken instead of what is asked for; `$name` is as the package itself needs `name`.
fn instead<'a>(text: &'a str, document: &'a Value<'a>) -> Vec<Replacement> {
    let mut instead = Vec::new();
    let own = ["overrides", "resolutions"].map(|table| json::get(document, table));
    let pnpm = json::get(document, "pnpm").and_then(|pnpm| json::get(pnpm, "overrides"));
    for table in own.into_iter().chain([pnpm]).flatten() {
        replaced(text, table, None, &mut instead);
    }
    for one in &mut instead {
        let Some(name) = asked(&one.by) else { continue };
        let own = |(table, _): &(&str, _)| said(json::get(document, table)?, &name);
        if let Some(how) = TABLES.iter().find_map(own) {
            one.by = dependency(&one.by.package, one.by.line, how);
        }
    }
    instead
}

/// `exports`, whatever is asked of it, or else `main`.
fn entries<'a>(text: &'a str, document: &'a Value<'a>) -> Vec<Entry> {
    let itself = |all| json::rows(text, all).all(|(name, ..)| !name.starts_with('.'));
    let named: Vec<(String, &Value)> = match json::get(document, "exports") {
        None => json::get(document, "main").map(|main| (String::new(), main)).into_iter().collect(),
        Some(exports) if itself(exports) => vec![(String::new(), exports)],
        Some(exports) => {
            let own = |name: &str| name.trim_start_matches('.').trim_start_matches('/').to_owned();
            json::rows(text, exports).map(|(name, _, value)| (own(name), value)).collect()
        }
    };
    let mut entries = Vec::new();
    for (name, value) in named {
        leaves(value, &mut |path: &str| {
            // `./features/*` is many, by what is there.
            if !path.contains('*') {
                entries.push(Entry { name: name.clone(), path: path.to_owned() });
            }
        });
    }
    entries
}

/// Gives `take` every text in `value`: under conditions, one name has several files.
fn leaves(value: &Value, take: &mut impl FnMut(&str)) {
    match value {
        Value::StringLit(text) => take(&text.value),
        Value::Object(all) => all.properties.iter().for_each(|one| leaves(&one.value, take)),
        Value::Array(all) => all.elements.iter().for_each(|one| leaves(one, take)),
        _ => {}
    }
}

/// `how` is a version, or says where the package is instead:
/// <https://docs.npmjs.com/cli/using-npm/package-spec>.
fn dependency(name: &str, line: u32, how: &str) -> Dependency {
    let own = Dependency { source: Source::Project, ..Dependency::new(name, line) };
    if let Some((kind, rest)) = how.split_once(':') {
        return match kind {
            "npm" => Dependency { source: Source::Registry, ..other(own, rest) },
            "workspace" if is_path(rest) => {
                Dependency { source: Source::Directory(rest.to_owned()), ..own }
            }
            "workspace" => other(own, rest),
            "file" if is_archive(rest) => {
                Dependency { source: Source::Address(how.to_owned()), ..own }
            }
            "file" | "link" | "portal" => {
                Dependency { source: Source::Directory(rest.to_owned()), ..own }
            }
            "catalog" => {
                let catalog = if rest.trim().is_empty() { DEFAULT } else { rest.trim() };
                Dependency { source: Source::Inherited(offered(catalog, name)), ..own }
            }
            _ => Dependency { source: Source::Address(how.to_owned()), ..own },
        };
    }
    if is_archive(how) && !how.contains(':') {
        return Dependency { source: Source::Address(how.to_owned()), ..own };
    }
    if is_path(how) {
        return Dependency { source: Source::Directory(how.to_owned()), ..own };
    }
    // `owner/name` of a repository: no version has a `/`.
    if how.contains('/') {
        return Dependency { source: Source::Address(how.to_owned()), ..own };
    }
    // Nothing is any version.
    let how = if how.trim().is_empty() { ANY } else { how };
    Dependency { version: Version::read(Some(how)), source: Source::Together, ..own }
}

/// What the catalog without a name is called.
const DEFAULT: &str = "default";

fn offered(catalog: &str, package: &str) -> String {
    format!("{catalog}:{package}")
}

/// The catalogs in `value`, as Bun has them: <https://bun.sh/docs/pm/catalogs>.
fn offers<'a>(text: &'a str, value: &'a Value<'a>) -> impl Iterator<Item = Offer> {
    let rows = move |all| json::rows(text, all);
    let one = json::get(value, "catalog").into_iter().flat_map(rows).map(|row| (DEFAULT, row));
    let more = json::get(value, "catalogs").into_iter().flat_map(rows);
    let more = more.flat_map(move |(catalog, _, all)| rows(all).map(move |row| (catalog, row)));
    one.chain(more).filter_map(|(catalog, (name, line, how))| {
        Some(offer(catalog, name, line, json::text(how)?))
    })
}

fn offer(catalog: &str, name: &str, line: u32, how: &str) -> Offer {
    Offer { name: offered(catalog, name), what: dependency(name, line, how) }
}

/// Gives `instead` what `table` says is taken instead: everywhere, or for what `of` needs.
/// <https://docs.npmjs.com/cli/configuring-npm/package-json#overrides>, and the same of others.
fn replaced<'a>(
    text: &'a str,
    table: &'a Value<'a>,
    of: Option<&str>,
    instead: &mut Vec<Replacement>,
) {
    for (key, line, how) in json::rows(text, table) {
        instead.extend(json::text(how).map(|how| replacement(key, line, how, of)));
        replaced(text, how, Some(overridden(key, of)), instead);
    }
}

/// What the `key` of an override is about: `one@1>other@2` and `one/other` are the other, and `.`
/// is what it is inside of.
fn overridden<'a>(key: &'a str, of: Option<&'a str>) -> &'a str {
    let last = key.rsplit('>').next().unwrap_or(key);
    let scope = last.rfind('@').filter(|at| *at > 0 && !last[*at..].contains('/'));
    let name = last[..scope.unwrap_or(last.len())].trim_start_matches("**/");
    if name == "." { of.unwrap_or(name) } else { name }
}

fn replacement(key: &str, line: u32, how: &str, of: Option<&str>) -> Replacement {
    let name = overridden(key, of);
    // One that is only for some says which in more than its name.
    let certain = key == "." || (name == key && of.is_none());
    let of = if certain { Version::Unsaid } else { Version::Unknown };
    Replacement { of, fitting: false, by: dependency(name, line, how) }
}

/// What `one`, when it is `$name`, is called.
fn asked(one: &Dependency) -> Option<String> {
    let Version::Is(version) = &one.version else { return None };
    version.strip_prefix('$').map(str::to_owned)
}

/// What the `pnpm-workspace.yaml` that is `text` says: <https://pnpm.io/settings>, and
/// <https://pnpm.io/catalogs>. One that is empty says nothing.
fn gather(text: &str) -> Result<Workspace> {
    let documents = MarkedYaml::load_from_str(text)?;
    let Some(document) = documents.first() else { return Ok(Workspace::new([])) };
    let packages = document.get("packages").and_then(|all| all.data.as_sequence());
    let packages = packages.into_iter().flatten().filter_map(|one| one.data.as_str());
    let one = document.get("catalog").into_iter().flat_map(rows).map(|row| (DEFAULT, row));
    let more = document.get("catalogs").and_then(|all| all.data.as_mapping()).into_iter().flatten();
    let more = more.filter_map(|(catalog, all)| Some((catalog.data.as_str()?, all)));
    let more = more.flat_map(|(catalog, all)| rows(all).map(move |row| (catalog, row)));
    let offers = one.chain(more);
    let instead = document.get("overrides").into_iter().flat_map(rows);
    Ok(Workspace {
        // What it does when nothing is said depends on which pnpm it is.
        links: document.get("linkWorkspacePackages").and_then(|links| {
            if links.data.as_str() == Some("deep") { Some(true) } else { links.data.as_bool() }
        }),
        offers: offers
            .map(|(catalog, (name, line, how))| offer(catalog, name, line, how))
            .collect(),
        instead: instead.map(|(key, line, how)| replacement(key, line, how, None)).collect(),
        ..Workspace::new(packages.map(str::to_owned))
    })
}

/// What the mapping `value` says in text: each key, its line and that.
fn rows<'a>(value: &'a MarkedYaml) -> impl Iterator<Item = (&'a str, u32, &'a str)> {
    let rows = value.data.as_mapping().into_iter().flatten();
    rows.filter_map(|(key, how)| {
        Some((key.data.as_str()?, key.span.start.line() as u32, how.data.as_str()?))
    })
}

/// Every version, and what has none.
const ANY: &str = "*";

/// Whether npm links a package of `version` where `needed` is asked for.
fn fits(version: Option<&str>, needed: &str) -> Option<bool> {
    if needed.trim() == ANY {
        return Some(true);
    }
    // A name, as `latest`, is a version only the registry knows.
    let range = Range::parse(needed).ok()?;
    Some(version.and_then(|it| Exact::parse(it).ok()).is_some_and(|it| it.satisfies(&range)))
}

fn is_archive(how: &str) -> bool {
    [".tgz", ".tar.gz", ".tar"].iter().any(|end| how.ends_with(end))
}

fn is_path(how: &str) -> bool {
    ["./", "../", "~/", "/"].iter().any(|start| how.starts_with(start)) || matches!(how, "." | "..")
}

/// `own`, when `rest` is `@scope/name@1`: that package, by this name. When it is only a version,
/// it is of the package itself.
fn other(own: Dependency, rest: &str) -> Dependency {
    let at = rest.rfind('@').filter(|at| *at > 0);
    let (package, version) = match at {
        Some(at) => (&rest[..at], &rest[at + 1..]),
        None if rest
            .starts_with(|first: char| first.is_ascii_digit() || "^~><=*".contains(first)) =>
        {
            return Dependency { version: Version::read(Some(rest)), ..own };
        }
        None => (rest, ""),
    };
    Dependency {
        package: package.to_owned(),
        renamed: true,
        version: Version::read(Some(version)),
        ..own
    }
}

pack::packager!(read, fits = fits, gather = gather, aliases = aliases);

#[cfg(test)]
mod tests {
    use anyhow::Result;
    use pack::{Purpose, Source, Version};

    use super::{dependency, fits, read};

    #[test]
    fn says_where_each_is_from() {
        let read = |how: &str| {
            let one = dependency("own", 1, how);
            (one.package, one.source, one.version)
        };
        let is = |text: &str| Version::Is(text.to_owned());
        let own = |source, version| ("own".to_owned(), source, version);
        let other = |name: &str, source, version| (name.to_owned(), source, version);
        assert_eq!(read("^19"), own(Source::Together, is("^19")));
        assert_eq!(read("npm:axios@1"), other("axios", Source::Registry, is("1")));
        assert_eq!(read("npm:@s/pkg@2"), other("@s/pkg", Source::Registry, is("2")));
        assert_eq!(read("npm:^1.2.3"), own(Source::Registry, is("^1.2.3")));
        assert_eq!(read("workspace:*"), own(Source::Project, is("*")));
        assert_eq!(read("workspace:bar@*"), other("bar", Source::Project, is("*")));
        for path in
            ["../near", "file:../near", "link:../near", "portal:../near", "workspace:../near"]
        {
            assert_eq!(read(path), own(Source::Directory("../near".to_owned()), Version::Unsaid));
        }
        for far in [
            "owner/far#main",
            "git+ssh://git@x.y/far.git",
            "https://x.y/far.tgz",
            "github:o/far",
            "./y.tgz",
            "x.tgz",
        ] {
            assert_eq!(read(far), own(Source::Address(far.to_owned()), Version::Unsaid));
        }
        assert_eq!(
            read("catalog:"),
            own(Source::Inherited("default:own".to_owned()), Version::Unsaid)
        );
        assert_eq!(
            read("catalog:old"),
            own(Source::Inherited("old:own".to_owned()), Version::Unsaid)
        );
    }

    #[test]
    fn links_what_fits() {
        assert_eq!(fits(Some("1.4.0"), "^1.2"), Some(true));
        assert_eq!(fits(Some("2.0.0"), "1.x || >=2.0.0 <3"), Some(true));
        assert_eq!(fits(Some("10.0.0"), "5.5.4"), Some(false));
        assert_eq!((fits(None, "*"), fits(None, "^1")), (Some(true), Some(false)));
        assert_eq!(fits(Some("1.0.0"), "latest"), None);
    }

    #[test]
    fn says_what_files_it_gives() -> Result<()> {
        let text = r#"{ "name": "page", "exports": { ".": { "types": "./a.d.ts", "default": "./a.js" }, "./b": "./src/b.js", "./c/*": "./c/*.js" },
            "peerDependencies": { "react": ">=18" }, "overrides": { "far": "owner/far", "deep": { "one": "1" } } }"#;
        let said = read(text, &[])?;
        let entries = said.entries.iter().map(|one| (&*one.name, &*one.path));
        assert_eq!(
            entries.collect::<Vec<_>>(),
            [("", "./a.d.ts"), ("", "./a.js"), ("b", "./src/b.js")]
        );
        assert_eq!(said.dependencies[0].purpose, Some(Purpose::Peer));
        let instead = said.instead.iter().map(|one| (&*one.by.package, one.of == Version::Unsaid));
        assert_eq!(instead.collect::<Vec<_>>(), [("far", true), ("one", false)]);
        Ok(())
    }
}
