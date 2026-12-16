//! Architects: in which order they work, whose work holds, and what one is told.

use std::path::Path;

use anyhow::{Context as _, Result, ensure};
use architect::{Architect, Definition, Done, ordered};
use host::Programs;
use repo::{Repo, View};
use spec::Rule;

use crate::offer;

/// Every architect there is, in the order they work: the release's, and those of the spec in
/// `directory`, which come before others of their name.
fn all(repo: Option<&Repo>) -> Result<Vec<Architect>> {
    let mut all = repo.map(Repo::architects).transpose()?.unwrap_or_default();
    for one in offer::architects()? {
        if !all.iter().any(|own| own.definition.name == one.definition.name) {
            all.push(one);
        }
    }
    ensure!(!all.is_empty(), "there are none: a release has some, and `architect` in arch.spec");
    ordered(all)
}

/// What `done` asks for and is not so in `repo`.
fn missing(repo: Option<&Repo>, done: &Done) -> Vec<String> {
    let Some(repo) = repo else { return vec!["there is no arch.spec".to_owned()] };
    let files = done.files.iter().filter(|file| repo.folder.existing(file).is_err());
    let mut missing: Vec<String> = files.map(|file| format!("there is no {file}")).collect();
    match repo.kept.spec() {
        Ok(spec) => {
            let is_used = |rule: &str| spec.checks.iter().any(|it| it.config.name == rule);
            let rules = done.rules.iter().filter(|rule| !is_used(rule));
            missing.extend(rules.map(|rule| format!("nothing is checked with `{rule}`")));
        }
        Err(error) => missing.push(format!("{error:#}")),
    }
    if done.clean {
        match repo.judge(Programs::Leave) {
            Ok(found) if found.findings.findings.is_empty() => {}
            Ok(found) => {
                missing.push(format!("`check` finds {}", found.findings.findings.len()));
            }
            Err(error) => missing.push(format!("{error:#}")),
        }
    }
    missing
}

/// Each, whether its work holds, and else what is missing.
pub(crate) fn list(directory: &Path, cache: &Path) -> Result<String> {
    let repo = Repo::find(directory, cache)?;
    let mut lines = Vec::new();
    for Architect { definition: one, .. } in all(repo.as_ref())? {
        let missing = missing(repo.as_ref(), &one.done);
        let state = if missing.is_empty() { "holds" } else { "to do" };
        let after = if one.after.is_empty() {
            String::new()
        } else {
            format!(", after {}", one.after.join(", "))
        };
        lines.push(format!("{} ({state}{after}): {}", one.name, one.about));
        lines.extend(missing.iter().map(|missing| format!("  {missing}")));
    }
    let spec = repo.as_ref().map(|repo| repo.kept.spec()).transpose().ok().flatten();
    let runs = |rule: &&Rule| !rule.run.is_empty();
    let unasked: Vec<&str> =
        spec.iter().flat_map(|spec| &spec.rules).filter(runs).map(|rule| &*rule.name).collect();
    if !unasked.is_empty() {
        let unasked = unasked.join(", ");
        lines.push(format!("not asked, as they run programs: {unasked}; `linter check` does"));
    }
    // It holds because somebody said that it may: who reads this is to know.
    let known = repo
        .map(|repo| repo.kept.seen())
        .transpose()?
        .flatten()
        .map_or(0, |seen| seen.problems.len());
    if known > 0 {
        lines.push(format!("{known} problems are accepted in {}, and still there", View::FILE));
    }
    Ok(lines.join("\n") + "\n")
}

/// The one called `name`, when those it waits for are done.
pub(crate) fn ready(directory: &Path, cache: &Path, name: &str) -> Result<Architect> {
    let repo = Repo::find(directory, cache)?;
    let all = all(repo.as_ref())?;
    let find = |name: &str| all.iter().position(|one| one.definition.name == name);
    let at = find(name).with_context(|| format!("no architect is called `{name}`"))?;
    for before in all[at].definition.after.iter().filter_map(|before| find(before)) {
        let Definition { name: before, done, .. } = &all[before].definition;
        let missing = missing(repo.as_ref(), done);
        ensure!(missing.is_empty(), "`{before}` comes first: {}", missing.join("; "));
    }
    all.into_iter().nth(at).context("it is there")
}

/// All that the one called `name` is told.
pub(crate) fn told(directory: &Path, cache: &Path, name: &str) -> Result<String> {
    let Architect { definition: one, knows, .. } = ready(directory, cache, name)?;
    let missing = missing(Repo::find(directory, cache)?.as_ref(), &one.done);
    let list =
        |all: &[String]| all.iter().map(|it| format!("`{it}`")).collect::<Vec<_>>().join(", ");
    let mut parts = vec![format!("# {}\n\n{}\n\n{}", one.name, one.about, one.brief.trim())];
    parts.push(format!("Tools of `linter` for this: {}.", list(&one.tools)));
    parts.push(format!("You may change {}, and nothing else. What else should change is a proposal, for the person.", list(&one.writes)));
    let holds = if missing.is_empty() {
        "It is done, as far as the linter can tell: look whether it still is right.".to_owned()
    } else {
        format!("The linter says when it is done. Until then:\n\n- {}", missing.join("\n- "))
    };
    parts.push(holds);
    parts.extend(knows.iter().map(|skill| skill.text.trim().to_owned()));
    Ok(parts.join("\n\n"))
}
