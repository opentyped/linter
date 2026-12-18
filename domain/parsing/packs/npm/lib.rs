//! What a `package.json` says: <https://docs.npmjs.com/cli/configuring-npm/package-json>, and
//! what pnpm and Yarn add to how a dependency is written.

mod aliases;
mod offered;

use anyhow::Result;
use nodejs_semver as semver;
use offered::entries;
use pack::{
    Called, Dependency, Fit, Key, Layout, Line, Linking, Mapping, Members, Offer, Offers, Pack,
    Package, Parent, Pattern, Purpose, Range, Replacement, Source, Stated, Text, Version,
    Visibility, Workspace,
    json::{Document, Value},
};
use saphyr::{LoadableYamlNode as _, MarkedYaml, SafelyIndex as _};

// linter:allow once -- each manager has tables of its own, and some share a name
const TABLES: [(&str, Purpose); 4] = [
    ("dependencies", Purpose::Use),
    ("optionalDependencies", Purpose::Use),
    ("peerDependencies", Purpose::Peer),
    ("devDependencies", Purpose::Development),
];

/// npm, and what pnpm, Yarn and Bun add to it.
struct Npm;

impl Pack for Npm {
    /// What the manifest that is `text` says.
    fn manifest(text: &Text, _: &[Text]) -> Result<Package> {
        let document = Document::strict(text)?;
        let document = document.root();
        let listed = |table: &str| {
            let rows = document.at(table).into_iter().flat_map(Value::entries);
            // What is not text is for what one of them needs: it has some of its own.
            let said =
                rows.filter_map(|(key, how)| Some(dependency(key.name, key.line, how.text()?)));
            said.collect::<Vec<_>>()
        };
        let needs = |(table, purpose): &(&str, Purpose)| {
            let listed = listed(table).into_iter();
            listed.map(|one| Dependency { purpose: Some(*purpose), ..one }).collect::<Vec<_>>()
        };
        let root = document.at("workspaces");
        // A list of them, or an object that has it.
        let packages = root.into_iter().chain(root.and_then(|root| root.at("packages")));
        let packages =
            packages.flat_map(Value::items).filter_map(Value::text).map(Pattern::written);
        Ok(Package {
            layout: Layout {
                roots: vec!["".into()],
                entries: entries(document),
                ..Layout::default()
            },
            dependencies: TABLES.iter().flat_map(needs).collect(),
            version: Version::written(document.at("version").and_then(Value::text)).into(),
            // Bun has its catalogs here; those of others are elsewhere.
            workspace: root.map(|root| Workspace {
                offers: Offers::Partial(offers(document).chain(offers(root)).collect()),
                ..Workspace::of(Members::of(packages))
            }),
            inherits: Some(Parent::Nearest),
            // Node looks in every `node_modules` above.
            visibility: Visibility::Installed,
            replacements: instead(document),
            ..Package::named(document.at("name").and_then(Value::text).map(str::to_owned))
        })
    }

    /// What the `pnpm-workspace.yaml` that is `text` says: <https://pnpm.io/settings>, and
    /// <https://pnpm.io/catalogs>. One that is empty says nothing.
    fn workspace(text: &Text) -> Result<Workspace> {
        let documents = MarkedYaml::load_from_str(text.content())?;
        let Some(document) = documents.first() else { return Ok(Workspace::of(Members::of([]))) };
        let packages = document.get("packages").and_then(|all| all.data.as_sequence());
        let packages = packages.into_iter().flatten().filter_map(|one| one.data.as_str());
        let one = document.get("catalog").into_iter().flat_map(rows).map(|row| (DEFAULT, row));
        let more =
            document.get("catalogs").and_then(|all| all.data.as_mapping()).into_iter().flatten();
        let more = more.filter_map(|(catalog, all)| Some((catalog.data.as_str()?, all)));
        let more = more.flat_map(|(catalog, all)| rows(all).map(move |row| (catalog, row)));
        let offers = one.chain(more);
        let instead = document.get("overrides").into_iter().flat_map(rows);
        let links = document.get("linkWorkspacePackages").map(|links| &links.data);
        let links = links
            .and_then(|it| if it.as_str() == Some("deep") { Some(true) } else { it.as_bool() });
        let members = Members::of(packages.map(Pattern::written));
        Ok(Workspace {
            linking: match links {
                Some(true) => Linking::WhenFits,
                Some(false) => Linking::Never,
                // What it does when nothing is said depends on which pnpm it is.
                None => Linking::Unknown,
            },
            offers: Offers::Known(
                offers.map(|(catalog, (key, how))| offer(catalog, key, how)).collect(),
            ),
            replacements: instead.map(|(key, how)| replacement(key, how, None)).collect(),
            ..Workspace::of(members)
        })
    }

    /// Whether npm links a package of `version` where `needed` is asked for.
    fn fits(version: Option<&Version>, range: &Range) -> Fit {
        if range.as_ref() == ANY {
            return Fit::Yes;
        }
        // A name, as `latest`, is a version only the registry knows.
        let Ok(range) = semver::Range::parse(range.as_ref()) else { return Fit::Unknown };
        let version = version.and_then(|it| semver::Version::parse(it.as_ref()).ok());
        version.is_some_and(|it| it.satisfies(&range)).into()
    }

    /// What a `tsconfig.json` or `jsconfig.json` names, or the `imports` of a `package.json`.
    fn names(name: &str, text: &Text) -> Result<Mapping> {
        if name == "package.json" { aliases::imports(text) } else { aliases::settings(text) }
    }
}

pack::module!(Npm);

/// What is taken instead of what is asked for; `$name` is as the package itself needs `name`.
fn instead(document: Value) -> Vec<Replacement> {
    let mut instead = Vec::new();
    let own = ["overrides", "resolutions"].map(|table| document.at(table));
    let pnpm = document.at("pnpm").and_then(|pnpm| pnpm.at("overrides"));
    for table in own.into_iter().chain([pnpm]).flatten() {
        replaced(table, None, &mut instead);
    }
    for one in &mut instead {
        let Some(name) = asked(&one.by) else { continue };
        let own = |(table, _): &(&str, _)| document.at(table)?.at(&name)?.text();
        if let Some(how) = TABLES.iter().find_map(own) {
            one.by = dependency(&one.by.package, one.by.line, how);
        }
    }
    instead
}

/// `how` is a version, or says where the package is instead:
/// <https://docs.npmjs.com/cli/using-npm/package-spec>.
fn dependency(name: &str, line: Line, how: &str) -> Dependency {
    let own = Dependency { source: Source::Member, ..Dependency::on(name, line) };
    if let Some((kind, rest)) = how.split_once(':') {
        return match kind {
            "npm" => Dependency { source: Source::Registry, ..other(own, rest) },
            "workspace" if is_path(rest) => {
                Dependency { source: Source::Local(rest.into()), ..own }
            }
            "workspace" => other(own, rest),
            "file" if is_archive(rest) => {
                Dependency { source: Source::Address(how.to_owned()), ..own }
            }
            "file" | "link" | "portal" => Dependency { source: Source::Local(rest.into()), ..own },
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
        return Dependency { source: Source::Local(how.into()), ..own };
    }
    // `owner/name` of a repository: no version has a `/`.
    if how.contains('/') {
        return Dependency { source: Source::Address(how.to_owned()), ..own };
    }
    // Nothing is any version.
    let how = if how.trim().is_empty() { ANY } else { how };
    Dependency { requirement: Range::written(Some(how)).into(), source: Source::Linked, ..own }
}

/// What the catalog without a name is called.
const DEFAULT: &str = "default";

fn offered(catalog: &str, package: &str) -> String {
    format!("{catalog}:{package}")
}

/// The catalogs in `value`, as Bun has them: <https://bun.sh/docs/pm/catalogs>.
fn offers(value: Value) -> impl Iterator<Item = Offer> {
    let one = value.at("catalog").into_iter().flat_map(Value::entries).map(|row| (DEFAULT, row));
    let more = value.at("catalogs").into_iter().flat_map(Value::entries);
    let more = more.flat_map(|(catalog, all)| all.entries().map(move |row| (catalog.name, row)));
    one.chain(more).filter_map(|(catalog, (key, how))| Some(offer(catalog, key, how.text()?)))
}

fn offer(catalog: &str, key: Key, how: &str) -> Offer {
    Offer { name: offered(catalog, key.name), dependency: dependency(key.name, key.line, how) }
}

/// Gives `instead` what `table` says is taken instead: everywhere, or for what `of` needs.
/// <https://docs.npmjs.com/cli/configuring-npm/package-json#overrides>, and the same of others.
fn replaced(table: Value, of: Option<&str>, instead: &mut Vec<Replacement>) {
    for (key, how) in table.entries() {
        instead.extend(how.text().map(|how| replacement(key, how, of)));
        replaced(how, Some(overridden(key.name, of)), instead);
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

fn replacement(key: Key, how: &str, of: Option<&str>) -> Replacement {
    let name = overridden(key.name, of);
    // One that is only for some says which in more than its name.
    let certain = key.name == "." || (name == key.name && of.is_none());
    let version = if certain { Stated::Unsaid } else { Stated::Unknown };
    Replacement { version, ..Replacement::of(dependency(name, key.line, how)) }
}

/// What `one`, when it is `$name`, is called.
fn asked(one: &Dependency) -> Option<String> {
    let Stated::Said(range) = &one.requirement else { return None };
    range.as_ref().strip_prefix('$').map(str::to_owned)
}

/// What the mapping `value` says in text: each key, its line and that.
fn rows<'a>(value: &'a MarkedYaml) -> impl Iterator<Item = (Key<'a>, &'a str)> {
    let rows = value.data.as_mapping().into_iter().flatten();
    rows.filter_map(|(key, how)| {
        let line = Line::from(key.span.start.line() as u32);
        Some((Key { name: key.data.as_str()?, line }, how.data.as_str()?))
    })
}

/// Every version, and what has none.
const ANY: &str = "*";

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
            return Dependency { requirement: Range::written(Some(rest)).into(), ..own };
        }
        None => (rest, ""),
    };
    Dependency {
        package: package.to_owned(),
        called: Called::Renamed(own.package.clone()),
        requirement: Range::written(Some(version)).into(),
        ..own
    }
}

#[cfg(test)]
mod tests {
    use anyhow::Result;
    use pack::{Line, Purpose, Range, Source, Stated, Text, Version};

    use pack::{Fit, Pack as _};

    use super::{Npm, dependency};

    #[test]
    fn says_where_each_is_from() {
        let read = |how: &str| {
            let one = dependency("own", Line::from(1), how);
            (one.package, one.source, one.requirement)
        };
        let is = |text: &str| Range::written(Some(text)).into();
        let own = |source, version| ("own".to_owned(), source, version);
        let other = |name: &str, source, version| (name.to_owned(), source, version);
        assert_eq!(read("^19"), own(Source::Linked, is("^19")));
        assert_eq!(read("npm:axios@1"), other("axios", Source::Registry, is("1")));
        assert_eq!(read("npm:@s/pkg@2"), other("@s/pkg", Source::Registry, is("2")));
        assert_eq!(read("npm:^1.2.3"), own(Source::Registry, is("^1.2.3")));
        assert_eq!(read("workspace:*"), own(Source::Member, is("*")));
        assert_eq!(read("workspace:bar@*"), other("bar", Source::Member, is("*")));
        for path in
            ["../near", "file:../near", "link:../near", "portal:../near", "workspace:../near"]
        {
            assert_eq!(read(path), own(Source::Local("../near".into()), Stated::Unsaid));
        }
        for far in [
            "owner/far#main",
            "git+ssh://git@x.y/far.git",
            "https://x.y/far.tgz",
            "github:o/far",
            "./y.tgz",
            "x.tgz",
        ] {
            assert_eq!(read(far), own(Source::Address(far.to_owned()), Stated::Unsaid));
        }
        assert_eq!(
            read("catalog:"),
            own(Source::Inherited("default:own".to_owned()), Stated::Unsaid)
        );
        assert_eq!(
            read("catalog:old"),
            own(Source::Inherited("old:own".to_owned()), Stated::Unsaid)
        );
    }

    #[test]
    fn links_what_fits() -> Result<()> {
        let fits = |version: Option<&str>, range: &str| -> Result<Fit> {
            let range = Range::written(Some(range)).ok_or_else(|| anyhow::anyhow!("no range"))?;
            Ok(Npm::fits(Version::written(version).as_ref(), &range))
        };
        assert_eq!(fits(Some("1.4.0"), "^1.2")?, Fit::Yes);
        assert_eq!(fits(Some("2.0.0"), "1.x || >=2.0.0 <3")?, Fit::Yes);
        assert_eq!(fits(Some("10.0.0"), "5.5.4")?, Fit::No);
        assert_eq!((fits(None, "*")?, fits(None, "^1")?), (Fit::Yes, Fit::No));
        assert_eq!(fits(Some("1.0.0"), "latest")?, Fit::Unknown);
        Ok(())
    }

    #[test]
    fn says_what_files_it_gives() -> Result<()> {
        let text = r#"{ "name": "page", "exports": { ".": { "types": "./a.d.ts", "default": "./a.js" }, "./b": "./src/b.js", "./c/*": "./c/*.js" },
            "peerDependencies": { "react": ">=18" }, "overrides": { "far": "owner/far", "deep": { "one": "1" } } }"#;
        let said = Npm::manifest(&Text::from(text), &[])?;
        let entries =
            said.layout.entries.iter().map(|one| (&*one.name, String::from(one.path.clone())));
        assert_eq!(
            entries.collect::<Vec<_>>(),
            [("*", ""), ("", "./a.d.ts"), ("", "./a.js"), ("b", "./src/b.js"), ("c/*", "./c/*.js")]
                .map(|(name, path)| (name, path.to_owned()))
        );
        assert_eq!(said.dependencies[0].purpose, Some(Purpose::Peer));
        let instead = said.replacements.iter();
        let instead = instead.map(|one| (&*one.by.package, one.version == Stated::Unsaid));
        assert_eq!(instead.collect::<Vec<_>>(), [("far", true), ("one", false)]);
        Ok(())
    }
}
