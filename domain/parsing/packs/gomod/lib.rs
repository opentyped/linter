//! What a `go.mod` says: <https://go.dev/ref/mod#go-mod-file>.

use anyhow::{Context as _, Result, ensure};
use pack::{
    Dependency, Fit, Layout, Line, Members, Pack, Package, Pattern, Purpose, Reach, Replacement,
    Requirement, Source, Text, Version, Visibility, Workspace,
};

/// Go's modules, as `go.mod` and `go.work` say.
struct Go;

impl Pack for Go {
    /// What the manifest that is `text` says.
    fn manifest(text: &Text, _: &[Text]) -> Result<Package> {
        let (mut name, mut dependencies, mut tools) = (None, Vec::new(), Vec::new());
        let mut instead = Vec::new();
        for Statement { line, words, comment } in statements(text)? {
            let words: Vec<&str> = words.iter().map(String::as_str).collect();
            match words.as_slice() {
                ["module", module] => name = Some((*module).to_owned()),
                ["tool", tool] => tools.push((*tool).to_owned()),
                ["require", module, version] => {
                    let purpose =
                        if is_indirect(&comment) { Purpose::Indirect } else { Purpose::Use };
                    dependencies.push(Dependency {
                        requirement: Requirement::written(Some(version)).unwrap_or_default(),
                        purpose: Some(purpose),
                        ..Dependency::on(module, line)
                    });
                }
                ["replace", module, rest @ ..] => instead.extend(replaced(module, rest, line)),
                _ => {}
            }
        }
        for tool in &tools {
            // Of two modules that have it, it is of the longer: one may be in the other.
            let all =
                dependencies.iter_mut().filter(|one: &&mut Dependency| is_in(tool, &one.package));
            if let Some(one) = all.max_by_key(|one| one.package.len()) {
                one.purpose = one
                    .purpose
                    .filter(|it| *it == Purpose::Indirect)
                    .or(Some(Purpose::Development));
            }
        }
        // Where each is from is for who knows the workspace to say; here, which version of itself.
        for one in &mut dependencies {
            one.source = Source::Linked;
            if let Some(requirement) = pinned(one, &instead) {
                one.requirement = requirement;
            }
        }
        Ok(Package {
            layout: Layout { roots: vec![String::new()], ..Layout::default() },
            dependencies,
            visibility: Visibility::Workspace,
            replacements: instead,
            ..Package::named(name)
        })
    }

    /// What the `go.work` that is `text` says: <https://go.dev/ref/mod#go-work-file>.
    fn workspace(text: &Text) -> Result<Workspace> {
        let (mut members, mut instead) = (Vec::new(), Vec::new());
        for Statement { line, words, .. } in statements(text)? {
            let words: Vec<&str> = words.iter().map(String::as_str).collect();
            match words.as_slice() {
                ["use", directory] => members.push(Pattern::Include((*directory).to_owned())),
                ["replace", module, rest @ ..] => instead.extend(replaced(module, rest, line)),
                _ => {}
            }
        }
        // Its own directory is one of them only when it says so.
        let members = Members::of(members).without_root();
        Ok(Workspace { replacements: instead, reach: Reach::Workspace, ..Workspace::of(members) })
    }

    /// A module of the workspace is taken whatever version is asked for.
    fn fits(_: Option<&str>, _: &str) -> Fit {
        Fit::Yes
    }
}

pack::guest!(Go);

/// `module [version] => directory` or `=> other version`: which version, and what instead.
fn replaced(module: &str, rest: &[&str], line: Line) -> Option<Replacement> {
    let at = rest.iter().position(|word| *word == "=>")?;
    let version = Version::written(rest[..at].first().copied()).unwrap_or_default();
    let source = match rest[at + 1..] {
        [directory] => Source::Local((*directory).into()),
        // Another version of itself.
        [other, _] if other == module => Source::Registry,
        [other, _] => Source::Address(other.to_owned()),
        _ => return None,
    };
    let requirement = Requirement::written(rest[at + 1..].get(1).copied()).unwrap_or_default();
    Some(Replacement {
        version,
        when_fits: false,
        by: Dependency { source, requirement, ..Dependency::on(module, line) },
    })
}

/// The version `one` takes instead of the one it needs, when another version of itself replaces
/// it.
fn pinned(one: &Dependency, instead: &[Replacement]) -> Option<Requirement> {
    let own = instead.iter().filter(|it| matches!(it.by.source, Source::Registry));
    let mut own = own.filter(|it| it.by.package == one.package);
    let of = |it: &&Replacement| match (&it.version, &one.requirement) {
        (Version::Unsaid, _) => true,
        (Version::Said(of), Requirement::Said(requirement)) => of == requirement,
        _ => false,
    };
    own.find(of).map(|it| it.by.requirement.clone())
}

/// Whether the package `path` is in `module`.
fn is_in(path: &str, module: &str) -> bool {
    path.strip_prefix(module).is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

/// `keyword word…`, a keyword before a block with each line in it.
struct Statement {
    line: Line,
    words: Vec<String>,
    comment: String,
}

fn statements(text: &Text) -> Result<Vec<Statement>> {
    let (mut all, mut block): (_, Option<String>) = (Vec::new(), None);
    for (number, text) in (1..).zip(text.content().lines()) {
        let line = Line::from(number);
        let (mut words, comment) =
            words(text).with_context(|| format!("line {number} does not read"))?;
        match words.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
            [] => continue,
            [")"] if block.take().is_some() => continue,
            [keyword, "("] => {
                block = Some((*keyword).to_owned());
                continue;
            }
            _ => {}
        }
        if let Some(keyword) = &block {
            words.insert(0, keyword.clone());
        }
        all.push(Statement { line, words, comment });
    }
    ensure!(block.is_none(), "a `(` is not closed");
    Ok(all)
}

/// The words of `line`, quoted ones without their quotes, and its comment; `None` when a quote
/// is not closed.
fn words(line: &str) -> Option<(Vec<String>, String)> {
    let (mut words, mut rest) = (Vec::new(), line.trim_start());
    while !rest.is_empty() {
        if let Some(comment) = rest.strip_prefix("//") {
            return Some((words, comment.trim().to_owned()));
        }
        let quote = rest.chars().next().filter(|first| matches!(first, '"' | '`'));
        let (word, after) = if let Some(quote) = quote {
            rest[1..].split_once(quote)?
        } else if rest.starts_with(['(', ')']) {
            rest.split_at(1)
        } else {
            let blank = rest.find([' ', '\t', '\r', '(', ')']).unwrap_or(rest.len());
            let end = rest.find("//").map_or(blank, |comment| comment.min(blank));
            rest.split_at(end)
        };
        words.push(word.to_owned());
        rest = after.trim_start();
    }
    Some((words, String::new()))
}

/// `// indirect`, which may go on after a `;`.
fn is_indirect(comment: &str) -> bool {
    comment.split(';').next().is_some_and(|first| first.trim() == "indirect")
}

#[cfg(test)]
mod tests {
    use anyhow::Result;
    use pack::{Purpose, Source, Text};

    use pack::Pack as _;

    use super::Go;

    const TEXT: &str = "module example.com/shop // ours\r\n
godebug default=go1.27
require github.com/a/one v1.2.3
require github.com/a/old v1.0.0 // indirect \r
require (
\tgithub.com/b/two v2.0.0+incompatible // why

\t// about three
\t\"github.com/c/three\" v0.1.0
\tgithub.com/d/four v0.0.0 // indirect; for tests
\tgolang.org/x/tools v0.1.0
)
replace github.com/b/two => ../two/
retract [v1.0.0, v1.1.0]
tool golang.org/x/tools/cmd/stringer
ignore (
\tnode
)";

    #[test]
    fn says_what_it_needs_itself() -> Result<()> {
        let said = Go::manifest(&Text::from(TEXT), &[])?;
        assert_eq!(said.name.as_deref(), Some("example.com/shop"));
        let own = said.dependencies.iter().filter(|one| one.purpose != Some(Purpose::Indirect));
        let all = own.map(|one| (&*one.package, &one.source, one.purpose));
        assert_eq!(
            all.collect::<Vec<_>>(),
            [
                ("github.com/a/one", &Source::Linked, Some(Purpose::Use)),
                ("github.com/b/two", &Source::Linked, Some(Purpose::Use)),
                ("github.com/c/three", &Source::Linked, Some(Purpose::Use)),
                ("golang.org/x/tools", &Source::Linked, Some(Purpose::Development)),
            ]
        );
        assert!(
            Go::manifest(&Text::from("require ("), &[])
                .is_err_and(|error| error.to_string().contains("not closed"))
        );
        Ok(())
    }

    #[test]
    fn a_tool_is_of_the_longest_module() -> Result<()> {
        let text = "require x.org/tools v1\nrequire x.org/tools/gopls v1 // indirect\ntool x.org/tools/gopls";
        let said = Go::manifest(&Text::from(text), &[])?;
        assert_eq!(said.dependencies[0].purpose, Some(Purpose::Use));
        Ok(())
    }
}
