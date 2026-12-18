//! What a `pyproject.toml` says:
//! <https://packaging.python.org/en/latest/specifications/pyproject-toml/>, and what uv and
//! Poetry add to it.

use anyhow::Result;
use pack::{
    Dependency, Manifest, Pack, Purpose, Replacement, Source, Text, Version, Workspace,
    toml::{Item, Root},
};

/// Lists of requirements. Who takes the package may ask for what is optional.
// linter:allow once -- each manager has tables of its own, and some share a name
const LISTS: [(&[&str], Purpose); 3] = [
    (&["build-system", "requires"], Purpose::Build),
    (&["project", "dependencies"], Purpose::Use),
    (&["tool", "uv", "dev-dependencies"], Purpose::Development),
];

/// Tables of such lists.
const GROUPS: [(&[&str], Purpose); 2] = [
    (&["project", "optional-dependencies"], Purpose::Use),
    (&["dependency-groups"], Purpose::Development),
];

/// Poetry's own tables, from before there was a standard.
const POETRY: [(&[&str], Purpose); 2] = [
    (&["tool", "poetry", "dependencies"], Purpose::Use),
    (&["tool", "poetry", "dev-dependencies"], Purpose::Development),
];

/// Python's packagers, as `pyproject.toml` says.
struct Pyproject;

impl Pack for Pyproject {
    /// What the manifest that is `text` says.
    fn manifest(text: &Text, _: &[Text]) -> Result<Manifest> {
        let document = Root::read(text)?;
        let document = document.item();
        let workspace = document.at(&["tool", "uv", "workspace"]).map(|workspace| {
            let texts = |key| workspace.at(&[key]).into_iter().flat_map(Item::texts);
            let out = texts("exclude").map(|path| format!("!{path}"));
            let mut workspace = Workspace::new(texts("members").map(str::to_owned).chain(out));
            // Those of the root are for all that do not say it themselves.
            let sources = document.at(SOURCES).into_iter().flat_map(Item::entries);
            let sources =
                sources.flat_map(|(key, how)| sourced(&named(key.name, key.line.into()), how));
            workspace.instead.extend(sources.map(Replacement::from));
            workspace
        });
        let instead = document.at(&["tool", "uv", "override-dependencies"]).into_iter();
        let instead = instead.flat_map(listed).map(Replacement::from);
        let text_at = |steps: &[&str]| document.at(steps).and_then(Item::text);
        let name = text_at(&["project", "name"]).or_else(|| text_at(&["tool", "poetry", "name"]));
        Ok(Manifest {
            // `PyYAML` is `yaml` in code, and only an installed one says so.
            called: None,
            roots: vec![String::new(), "src".to_owned()],
            dependencies: needed(document),
            workspace,
            ..Manifest::new(name.map(normal))
        }
        .replacing(instead))
    }
}

pack::module!(Pyproject);

/// All that `document` needs, in whichever table it is said.
fn needed(document: Item) -> Vec<Dependency> {
    let mut all = Vec::new();
    for (list, purpose) in LISTS {
        let list = document.at(list).into_iter().flat_map(listed);
        all.extend(list.map(|one| one.of(purpose)));
    }
    for (name, purpose) in GROUPS {
        // An extra is what who takes the package may ask for.
        let optional = name == GROUPS[0].0;
        let groups = document.at(name).into_iter().flat_map(Item::entries);
        let lists = groups.flat_map(|(_, list)| listed(list));
        all.extend(lists.map(|one| Dependency { optional, ..one.of(purpose) }));
    }
    let stated = all.len();
    let groups = document.at(&["tool", "poetry", "group"]).into_iter().flat_map(Item::entries);
    let groups = groups.filter_map(|(_, group)| Some((group.at(&["dependencies"])?, GROUPS[1].1)));
    let tables = POETRY.iter().filter_map(|(table, of)| Some((document.at(table)?, *of)));
    for (table, purpose) in tables.chain(groups) {
        // Python itself is no package.
        for (key, how) in table.entries().filter(|(key, _)| key.name != "python") {
            let own = named(key.name, key.line.into()).of(purpose);
            let same =
                |one: &Dependency| (&one.package, one.purpose) == (&own.package, own.purpose);
            match all[..stated].iter().position(same) {
                // What the standard table has too is only told more of here.
                Some(at) => all[at] = sourced(&all[at], how).swap_remove(0),
                None => all.extend(sourced(&own, how)),
            }
        }
    }
    // uv says apart where one is taken from.
    let sources = document.at(SOURCES);
    let source = |name: &str| sources?.entries().find(|(key, _)| normal(key.name) == name);
    let each = all.into_iter().flat_map(|one| match source(&one.package) {
        Some((_, how)) => sourced(&one, how),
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
const SOURCES: &[&str] = &["tool", "uv", "sources"];

/// `one`, from where `how`, a version or a table, says; from each of several, by where it runs:
/// one at least.
fn sourced(one: &Dependency, how: Item) -> Vec<Dependency> {
    let each = how
        .items()
        .flat_map(|how| sourced(&Dependency { line: how.line().into(), ..one.clone() }, how));
    let each: Vec<_> = each.map(|one| Dependency { version: Version::Unknown, ..one }).collect();
    if !each.is_empty() {
        return each;
    }
    let said = |key| how.at(&[key]).and_then(Item::text);
    let source = match (said("git").or_else(|| said("url")), said("path")) {
        _ if how.at(&["workspace"]).and_then(Item::boolean) == Some(true) => Source::Project,
        (Some(address), _) => Source::Address(address.to_owned()),
        (_, Some(path)) => Source::Directory(path.to_owned()),
        // Another registry.
        _ => one.source.clone(),
    };
    let version = match how.text().or_else(|| said("version")) {
        // Only somewhere: elsewhere it may be another.
        _ if said("markers").or_else(|| said("python")).is_some() => Version::Unknown,
        Some(version) => Version::read(Some(version)),
        None => one.version.clone(),
    };
    // Poetry's extras.
    let optional = one.optional || how.at(&["optional"]).and_then(Item::boolean) == Some(true);
    vec![Dependency { source, version, optional, ..one.clone() }]
}

/// What the list `value` says is needed. What is not text includes another group, which is there
/// itself.
fn listed(value: Item) -> impl Iterator<Item = Dependency> {
    value.items().filter_map(|one| Some(dependency(one.text()?, one.line().into())))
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

#[cfg(test)]
mod tests {
    use anyhow::Result;
    use pack::{Purpose, Source, Text, Version};

    use pack::Pack as _;

    use super::{Pyproject, dependency};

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
        let said = Pyproject::manifest(&Text::from(text), &[])?;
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
