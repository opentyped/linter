//! What a `pyproject.toml` says:
//! <https://packaging.python.org/en/latest/specifications/pyproject-toml/>, and what uv and
//! Poetry add to it.

use anyhow::Result;
use document::Value;
use pack::{Dependency, Manifest, Purpose, Replacement, Source, Version, Workspace};

/// Lists of requirements. Who takes the package may ask for what is optional.
const LISTS: [(&str, Purpose); 5] = [
    ("build-system.requires", Purpose::Build),
    ("project.dependencies", Purpose::Use),
    ("project.optional-dependencies.*", Purpose::Use),
    ("dependency-groups.*", Purpose::Development),
    ("tool.uv.dev-dependencies", Purpose::Development),
];

/// Poetry's own tables, from before there was a standard.
const POETRY: [(&str, Purpose); 3] = [
    ("tool.poetry.dependencies", Purpose::Use),
    ("tool.poetry.dev-dependencies", Purpose::Development),
    ("tool.poetry.group.*.dependencies", Purpose::Development),
];

/// What the manifest that is `text` says.
fn read(text: &str, _: &[String]) -> Result<Manifest> {
    let document = Value::toml(text)?;
    let workspace = document.at("tool.uv.workspace").into_iter().next().map(|workspace| {
        let out = workspace.texts("exclude").map(|path| format!("!{path}"));
        let mut workspace = Workspace::new(workspace.texts("members").chain(out));
        // Those of the root are for all that do not say it themselves.
        let sources = document.rows(SOURCES);
        let sources = sources.flat_map(|(name, line, how)| sourced(&named(name, line), how));
        workspace.instead.extend(sources.map(Replacement::from));
        workspace
    });
    let instead = document.items("tool.uv.override-dependencies");
    let instead = instead.filter_map(|(line, one)| Some(dependency(one.text()?, line).into()));
    let name = document.text_at("project.name").or_else(|| document.text_at("tool.poetry.name"));
    Ok(Manifest {
        // `PyYAML` is `yaml` in code, and only an installed one says so.
        called: None,
        roots: vec![String::new(), "src".to_owned()],
        dependencies: needed(&document),
        workspace,
        ..Manifest::new(name.map(normal))
    }
    .replacing(instead))
}

/// All that `document` needs, in whichever table it is said.
fn needed(document: &Value) -> Vec<Dependency> {
    let mut all = Vec::new();
    for (list, purpose) in LISTS {
        // What is not text includes another group, which is here itself.
        let listed = document.items(list).filter_map(|(line, one)| Some((line, one.text()?)));
        all.extend(listed.map(|(line, one)| dependency(one, line).of(purpose)));
    }
    let stated = all.len();
    for (table, purpose) in POETRY {
        // Python itself is no package.
        for (name, line, how) in document.rows(table).filter(|(name, ..)| *name != "python") {
            let own = named(name, line).of(purpose);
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
    let source = |name: &str| document.rows(SOURCES).find(|(one, ..)| normal(one) == name);
    let each = all.into_iter().flat_map(|one| match source(&one.package) {
        Some((.., how)) => sourced(&one, how),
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
fn sourced(one: &Dependency, how: &Value) -> Vec<Dependency> {
    if let Value::List(several) = how {
        let each = several
            .iter()
            .flat_map(|(line, how)| sourced(&Dependency { line: *line, ..one.clone() }, how));
        let each: Vec<_> =
            each.map(|one| Dependency { version: Version::Unknown, ..one }).collect();
        return if each.is_empty() { vec![one.clone()] } else { each };
    }
    let said = |key| how.text_at(key);
    let source = match (said("git").or_else(|| said("url")), said("path")) {
        _ if how.flag_at("workspace") == Some(true) => Source::Project,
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
    vec![Dependency { source, version, ..one.clone() }]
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
