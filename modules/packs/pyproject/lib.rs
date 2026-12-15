//! What a `pyproject.toml` says:
//! <https://packaging.python.org/en/latest/specifications/pyproject-toml/>, and what uv and
//! Poetry add to it.

use anyhow::Result;
use pack::{Dependency, Manifest, Purpose, Replacement, Source, Version, Workspace};
use toml::de::{DeTable, DeValue};

/// Lists of requirements. Who takes the package may ask for what is optional.
const LISTS: [(&str, Purpose); 3] = [
    ("build-system.requires", Purpose::Build),
    ("project.dependencies", Purpose::Use),
    ("tool.uv.dev-dependencies", Purpose::Development),
];

/// Tables of such lists.
const GROUPS: [(&str, Purpose); 2] =
    [("project.optional-dependencies", Purpose::Use), ("dependency-groups", Purpose::Development)];

/// Poetry's own tables, from before there was a standard.
const POETRY: [(&str, Purpose); 2] = [
    ("tool.poetry.dependencies", Purpose::Use),
    ("tool.poetry.dev-dependencies", Purpose::Development),
];

/// What the manifest that is `text` says.
fn read(text: &str, _: &[String]) -> Result<Manifest> {
    let document = DeValue::Table(DeTable::parse(text)?.into_inner());
    let workspace = at(&document, "tool.uv.workspace").map(|workspace| {
        let out = texts(workspace, "exclude").map(|path| format!("!{path}"));
        let mut workspace = Workspace::new(texts(workspace, "members").chain(out));
        // Those of the root are for all that do not say it themselves.
        let sources = at(&document, SOURCES).into_iter().flat_map(|all| rows(text, all));
        let sources = sources.flat_map(|(name, line, how)| sourced(text, &named(name, line), how));
        workspace.instead.extend(sources.map(Replacement::from));
        workspace
    });
    let instead = at(&document, "tool.uv.override-dependencies").into_iter();
    let instead = instead.flat_map(|all| listed(text, all)).map(Replacement::from);
    let name = said(&document, "project.name").or_else(|| said(&document, "tool.poetry.name"));
    Ok(Manifest {
        // `PyYAML` is `yaml` in code, and only an installed one says so.
        called: None,
        roots: vec![String::new(), "src".to_owned()],
        dependencies: needed(text, &document),
        workspace,
        ..Manifest::new(name.map(normal))
    }
    .replacing(instead))
}

/// All that `document` needs, in whichever table it is said.
fn needed(text: &str, document: &DeValue) -> Vec<Dependency> {
    let mut all = Vec::new();
    for (list, purpose) in LISTS {
        let list = at(document, list).into_iter().flat_map(|list| listed(text, list));
        all.extend(list.map(|one| one.of(purpose)));
    }
    for (groups, purpose) in GROUPS {
        let groups = at(document, groups).into_iter().flat_map(|groups| rows(text, groups));
        let lists = groups.flat_map(|(.., list)| listed(text, list));
        all.extend(lists.map(|one| one.of(purpose)));
    }
    let stated = all.len();
    let groups = at(document, "tool.poetry.group").into_iter().flat_map(|all| rows(text, all));
    // linter:allow once -- each manager has tables of its own, and some share a name
    let groups = groups.filter_map(|(.., group)| Some((at(group, "dependencies")?, GROUPS[1].1)));
    let tables = POETRY.iter().filter_map(|(table, of)| Some((at(document, table)?, *of)));
    for (table, purpose) in tables.chain(groups) {
        // Python itself is no package.
        for (name, line, how) in rows(text, table).filter(|(name, ..)| *name != "python") {
            let own = named(name, line).of(purpose);
            let same =
                |one: &Dependency| (&one.package, one.purpose) == (&own.package, own.purpose);
            match all[..stated].iter().position(same) {
                // What the standard table has too is only told more of here.
                Some(at) => all[at] = sourced(text, &all[at], how).swap_remove(0),
                None => all.extend(sourced(text, &own, how)),
            }
        }
    }
    // uv says apart where one is taken from.
    let sources = at(document, SOURCES);
    let source = |name: &str| rows(text, sources?).find(|(one, ..)| normal(one) == name);
    let each = all.into_iter().flat_map(|one| match source(&one.package) {
        Some((.., how)) => sourced(text, &one, how),
        None => vec![one],
    });
    each.collect()
}

/// One name however it is written: `Py_YAML` is `py-yaml`.
/// <https://packaging.python.org/en/latest/specifications/name-normalization/>
fn normal(name: &str) -> String {
    let parts = name.split(['-', '_', '.']).filter(|part| !part.is_empty());
    parts.collect::<Vec<_>>().join("-").to_lowercase()
}

fn named(name: &str, line: u32) -> Dependency {
    Dependency { called: None, ..Dependency::new(&normal(name), line) }
}

/// Where uv says what is taken from where.
const SOURCES: &str = "tool.uv.sources";

/// `one`, from where `how`, a version or a table, says; from each of several, by where it runs:
/// one at least.
fn sourced(text: &str, one: &Dependency, how: &DeValue) -> Vec<Dependency> {
    if let DeValue::Array(several) = how {
        let each = several.iter().flat_map(|how| {
            let line = pack::line(text, how.span().start);
            sourced(text, &Dependency { line, ..one.clone() }, how.get_ref())
        });
        let each: Vec<_> =
            each.map(|one| Dependency { version: Version::Unknown, ..one }).collect();
        return if each.is_empty() { vec![one.clone()] } else { each };
    }
    let said = |key| said(how, key);
    let source = match (said("git").or_else(|| said("url")), said("path")) {
        _ if at(how, "workspace").and_then(DeValue::as_bool) == Some(true) => Source::Project,
        (Some(address), _) => Source::Address(address.to_owned()),
        (_, Some(path)) => Source::Directory(path.to_owned()),
        // Another registry.
        _ => one.source.clone(),
    };
    let version = match how.as_str().or_else(|| said("version")) {
        // Only somewhere: elsewhere it may be another.
        _ if said("markers").or_else(|| said("python")).is_some() => Version::Unknown,
        Some(version) => Version::read(Some(version)),
        None => one.version.clone(),
    };
    vec![Dependency { source, version, ..one.clone() }]
}

/// What the list `value` says is needed. What is not text includes another group, which is there
/// itself.
fn listed<'a>(text: &'a str, value: &'a DeValue<'a>) -> impl Iterator<Item = Dependency> {
    let list = value.as_array().into_iter().flatten();
    list.filter_map(|one| {
        Some(dependency(one.get_ref().as_str()?, pack::line(text, one.span().start)))
    })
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

/// `requests[socks]>=2; os_name == "nt"` or `name @ https://…`:
/// <https://packaging.python.org/en/latest/specifications/dependency-specifiers/>.
fn dependency(text: &str, line: u32) -> Dependency {
    let end = text.find(|it: char| !it.is_ascii_alphanumeric() && !"-_.".contains(it));
    let (name, rest) = text.split_at(end.unwrap_or(text.len()));
    let rest = rest.trim_start();
    let rest =
        rest.strip_prefix('[').and_then(|rest| Some(rest.split_once(']')?.1)).unwrap_or(rest);
    let own = named(name, line);
    if let Some(address) = rest.trim_start().strip_prefix('@') {
        let address = address.split(" ;").next().unwrap_or_default().trim().to_owned();
        return Dependency { source: Source::Address(address), ..own };
    }
    let (version, only) = rest.split_once(';').unwrap_or((rest, ""));
    let version = match only.trim() {
        "" => Version::read(Some(version.trim().trim_matches(['(', ')']))),
        // Only somewhere: elsewhere it may be another.
        _ => Version::Unknown,
    };
    Dependency { version, ..own }
}

pack::packager!(read);

#[cfg(test)]
mod tests {
    use anyhow::Result;
    use pack::{Purpose, Source, Version};

    use super::{dependency, read};

    #[test]
    fn takes_a_requirement_apart() {
        let socks = dependency("requests[socks]>=2, <3", 1);
        assert_eq!(
            (&*socks.package, socks.version),
            ("requests", Version::Is(">=2, <3".to_owned()))
        );
        let some = dependency("requests==1; os_name == \"nt\"", 1);
        assert_eq!(some.version, Version::Unknown);
        assert_eq!(dependency("Py_YAML", 1).package, "py-yaml");
        let far = dependency("far @ https://x.y/far.zip ; python_version > \"3\"", 1);
        assert_eq!(far.source, Source::Address("https://x.y/far.zip".to_owned()));
    }

    #[test]
    fn knows_what_tools_add() -> Result<()> {
        let text = r#"
            [build-system]
            requires = ["hatchling"]
            [project]
            name = "My.App"
            dependencies = ["near", "own"]
            [tool.uv.sources]
            near = { path = "../near" }
            own = { workspace = true }
            [tool.poetry.group.dev.dependencies]
            python = "^3"
            far = { git = "https://x.y/far" }
        "#;
        let said = read(text, &[])?;
        assert_eq!(said.name.as_deref(), Some("my-app"));
        let all = said.dependencies.iter().map(|one| (&*one.package, &one.source, one.purpose));
        assert_eq!(
            all.collect::<Vec<_>>(),
            [
                ("hatchling", &Source::Registry, Some(Purpose::Build)),
                ("near", &Source::Directory("../near".to_owned()), Some(Purpose::Use)),
                ("own", &Source::Project, Some(Purpose::Use)),
                ("far", &Source::Address("https://x.y/far".to_owned()), Some(Purpose::Development)),
            ]
        );
        Ok(())
    }
}
