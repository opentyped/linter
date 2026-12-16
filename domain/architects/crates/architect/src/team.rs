use std::path::Path;

use anyhow::{Context as _, Result, ensure};
use arch::{Accepted, Arch, Programs};
use catalog::{Catalog, Entry, Subject};
use source::Cache;
use spec::Spoken;

use crate::{Architect, Definition, Done, ordered};

/// The architects of a repository, in the order they work.
pub struct Team {
    arch: Option<Arch>,
    all: Vec<Architect>,
}

/// The one `entry` of a release is.
fn offered(entry: &Entry) -> Result<Architect> {
    let definition = entry.definition.as_ref().context("it is no architect")?;
    let skill = |name: &str| entry.skills.get(name).cloned().context("it is not there");
    Architect::parse(definition, skill).with_context(|| entry.name.clone())
}

/// The one the file at `path` of `arch` is: its skills are in `skills`, beside the directory it is in.
fn own(arch: &Arch, path: &str) -> Result<Architect> {
    let skills = Path::new(path).parent().and_then(Path::parent).context("it is in none")?;
    let skill = |name: &str| {
        let path = skills.join("skills").join(format!("{name}.md"));
        arch.folder.text(path.to_str().context("it is not UTF-8")?)
    };
    Architect::parse(&arch.folder.text(path)?, skill).with_context(|| path.to_owned())
}

impl Team {
    /// The one of the repository `directory` is in: those its spec names, and those of `catalog`, a
    /// release's, that have no other's name. Downloads are kept in `cache`.
    ///
    /// # Errors
    ///
    /// When one does not read, or there are none.
    pub fn of(directory: &Path, cache: &Cache, catalog: Option<&Catalog>) -> Result<Self> {
        let arch = Arch::find(directory, cache)?;
        let mut all = Vec::new();
        if let Some(arch) = &arch {
            for Spoken { path, .. } in &arch.kept.spec()?.architects {
                all.push(own(arch, path)?);
            }
        }
        let entries = catalog.iter().flat_map(|catalog| &catalog.entries);
        for entry in entries.filter(|entry| entry.subject == Subject::Architect) {
            if !all.iter().any(|one: &Architect| one.definition.name == entry.name) {
                all.push(offered(entry)?);
            }
        }
        ensure!(
            !all.is_empty(),
            "there are none: a release has some, and `architect` in arch.spec"
        );
        Ok(Self { arch, all: ordered(all)? })
    }

    /// Each of them.
    #[must_use]
    pub fn all(&self) -> &[Architect] {
        &self.all
    }

    /// What `done` asks for and is not so.
    #[must_use]
    pub fn missing(&self, done: &Done) -> Vec<String> {
        let Some(arch) = &self.arch else { return vec!["there is no arch.spec".to_owned()] };
        let files = done.files.iter().filter(|file| arch.folder.existing(file).is_err());
        let mut missing: Vec<String> = files.map(|file| format!("there is no {file}")).collect();
        match arch.kept.spec() {
            Ok(spec) => {
                let is_used = |rule: &str| spec.checks.iter().any(|it| it.config.name == rule);
                let rules = done.rules.iter().filter(|rule| !is_used(rule));
                missing.extend(rules.map(|rule| format!("nothing is checked with `{rule}`")));
            }
            Err(error) => missing.push(format!("{error:#}")),
        }
        if done.clean {
            match arch.judge(Programs::Leave) {
                Ok(found) if found.findings.findings.is_empty() => {}
                Ok(found) => {
                    missing.push(format!("`check` finds {}", found.findings.findings.len()));
                }
                Err(error) => missing.push(format!("{error:#}")),
            }
        }
        missing
    }

    /// The one called `name`, when those it waits for are done.
    ///
    /// # Errors
    ///
    /// When there is none, or another comes first.
    pub fn ready(&self, name: &str) -> Result<&Architect> {
        let find = |name: &str| self.all.iter().find(|one| one.definition.name == name);
        let one = find(name).with_context(|| format!("no architect is called `{name}`"))?;
        for before in one.definition.after.iter().filter_map(|before| find(before)) {
            let Definition { name: before, done, .. } = &before.definition;
            let missing = self.missing(done);
            ensure!(missing.is_empty(), "`{before}` comes first: {}", missing.join("; "));
        }
        Ok(one)
    }

    /// All that `one` is told.
    #[must_use]
    pub fn told(&self, one: &Architect) -> String {
        let Architect { definition: one, knows, .. } = one;
        let missing = self.missing(&one.done);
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
        parts.join("\n\n")
    }

    /// Each on a line, whether its work holds, and else what is missing.
    ///
    /// # Errors
    ///
    /// When what is accepted does not read.
    pub fn says(&self) -> Result<Vec<String>> {
        let mut lines = Vec::new();
        for Architect { definition: one, .. } in &self.all {
            let missing = self.missing(&one.done);
            let state = if missing.is_empty() { "holds" } else { "to do" };
            let after = one.after.join(", ");
            let after = if after.is_empty() { after } else { format!(", after {after}") };
            lines.push(format!("{} ({state}{after}): {}", one.name, one.about));
            lines.extend(missing.iter().map(|missing| format!("  {missing}")));
        }
        let Some(arch) = &self.arch else { return Ok(lines) };
        let spec = arch.kept.spec().ok();
        let runs = spec.iter().flat_map(|spec| &spec.rules).filter(|rule| !rule.run.is_empty());
        let unasked = runs.map(|rule| &*rule.name).collect::<Vec<_>>().join(", ");
        if !unasked.is_empty() {
            lines.push(format!("not asked, as they run programs: {unasked}; `linter check` does"));
        }
        // It holds because somebody said that it may: who reads this is to know.
        let known = arch.kept.accepted()?.map_or(0, |accepted| accepted.problems.len());
        if known > 0 {
            lines.push(format!(
                "{known} problems are accepted in {}, and still there",
                Accepted::FILE
            ));
        }
        Ok(lines)
    }
}
