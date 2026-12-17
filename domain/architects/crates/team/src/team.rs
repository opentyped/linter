use std::path::Path;

use anyhow::{Context as _, Result, ensure};
use arch::{Accepted, Arch, Programs};
use include_dir::{Dir, include_dir};
use source::Cache;
use spec::Spoken;

use crate::{Architect, Definition, Done, Looks, ordered};

/// The architects of a repository, in the order they work.
pub struct Team {
    arch: Option<Arch>,
    all: Vec<Architect>,
}

/// Those every program knows, and what they should know.
static AGENTS: Dir = include_dir!("$CARGO_MANIFEST_DIR/../../agents");
static SKILLS: Dir = include_dir!("$CARGO_MANIFEST_DIR/../../skills");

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
    /// The one of the repository `directory` is in: those its spec names, and those every program knows
    /// that have no other's name. Downloads are kept in `cache`.
    ///
    /// # Errors
    ///
    /// When one does not read.
    pub fn of(directory: &Path, cache: &Cache) -> Result<Self> {
        let arch = Arch::find(directory, cache)?;
        let mut all = Vec::new();
        if let Some(arch) = &arch {
            for Spoken { path, .. } in &arch.kept.spec()?.architects {
                all.push(own(arch, path)?);
            }
        }
        for file in AGENTS.files() {
            let one = Architect::known(file, &SKILLS)?;
            if !all.iter().any(|own: &Architect| own.definition.name == one.definition.name) {
                all.push(one);
            }
        }
        let mut all = ordered(all)?;
        // Who changes something first, who says what is wrong next, who sums that up last: each as it waits.
        all.sort_by_key(|one| match one.definition.looks {
            _ if !one.definition.writes.is_empty() => 0,
            Looks::Notes => 2,
            Looks::Whole | Looks::Parts => 1,
        });
        Ok(Self { arch, all })
    }

    /// What its repository is held to, when it is held to something.
    pub(crate) const fn arch(&self) -> Option<&Arch> {
        self.arch.as_ref()
    }

    /// Each of them.
    #[must_use]
    pub fn all(&self) -> &[Architect] {
        &self.all
    }

    /// The one called `name`.
    ///
    /// # Errors
    ///
    /// When there is none.
    pub fn find(&self, name: &str) -> Result<&Architect> {
        let found = self.all.iter().find(|one| one.definition.name == name);
        found.with_context(|| format!("no architect is called `{name}`"))
    }

    /// What `done` asks for and is not so.
    #[must_use]
    pub fn missing(&self, done: &Done) -> Vec<String> {
        if !done.is_held() {
            return Vec::new();
        }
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
        let one = self.find(name)?;
        for before in &one.definition.after {
            let before = self.find(before)?;
            let Definition { name: before, done, .. } = &before.definition;
            let missing = self.missing(done);
            ensure!(missing.is_empty(), "`{before}` comes first: {}", missing.join("; "));
        }
        Ok(one)
    }

    /// All that `one` is told, for `part` of the code or all of it.
    #[must_use]
    pub fn told(&self, one: &Architect, part: Option<&str>) -> String {
        let Architect { definition: one, knows, .. } = one;
        let missing = self.missing(&one.done);
        let list =
            |all: &[String]| all.iter().map(|it| format!("`{it}`")).collect::<Vec<_>>().join(", ");
        let mut parts = vec![format!("# {}\n\n{}\n\n{}", one.name, one.about, one.brief.trim())];
        parts.push(format!("Tools for this: {}.", list(&one.tools)));
        parts.extend(part.map(|part| {
            format!(
                "Your part is {part}. Look at nothing else: others have the rest, at the same time."
            )
        }));
        parts.push(if one.looks == Looks::Notes {
            "You change nothing, and note nothing. Your answer is the report: for whoever has not seen this code, \
             short, and what you say is in the notes."
                .to_owned()
        } else if one.writes.is_empty() {
            "You change nothing. What you find you say with `note`, on the very thing it is about: what is wrong, why that \
             matters, and how to fix it, in two or three sentences. Whoever works on that code next reads it there. Say only what \
             you have looked at, and nothing twice. Notes of your own that are there already are from an earlier time, and go when you \
             are done: say again what still holds."
                .to_owned()
        } else {
            let own = list(&one.writes);
            format!("You may change {own}, and nothing else. What else should change is a proposal, for the person.")
        });
        if !missing.is_empty() {
            parts.push(format!(
                "The linter says when it is done. Until then:\n\n- {}",
                missing.join("\n- ")
            ));
        } else if !one.writes.is_empty() {
            let well = "It is done, as far as the linter can tell: look whether it still is right.";
            parts.push(well.to_owned());
        }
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
            let state = match (one.writes.is_empty(), missing.is_empty()) {
                _ if one.looks == Looks::Notes => "sums up what the others said, last",
                (true, _) => "says what is wrong",
                (_, true) => "holds",
                _ => "to do",
            };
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
