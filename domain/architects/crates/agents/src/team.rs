use std::path::{Path, PathBuf};

use anyhow::{Context as _, Result, anyhow, ensure};
use arch::{Accepted, Arch, Programs};
use include_dir::{Dir, include_dir};
use source::{Cache, Files};
use spec::Spoken;

use crate::{Architect, Definition, Done, ordered, subject::Subject};

/// The architects of a repository, in the order they work.
pub struct Team {
    /// Where its repository is.
    root: PathBuf,
    arch: Option<Arch>,
    all: Vec<Architect>,
}

/// Those every program knows, and what they should know.
static AGENTS: Dir = include_dir!("$CARGO_MANIFEST_DIR/../../agents");
static SKILLS: Dir = include_dir!("$CARGO_MANIFEST_DIR/../../skills");

/// The one the file at `path` of `arch` is: its skills are in `skills`, beside the directory it is in.
fn own(arch: &Arch, path: &str) -> Result<Architect> {
    // Of one at the root, they are at the root too.
    let skills = Path::new(path).parent().and_then(Path::parent).unwrap_or_else(|| Path::new(""));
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
                let one = own(arch, path)?;
                let name = &one.definition.name;
                let taken = all.iter().any(|other: &Architect| other.definition.name == *name);
                let refused = || anyhow!("another architect of the spec is called `{name}`");
                ensure!(!taken, refused().context(path.clone()));
                all.push(one);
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
        all.sort_by_key(|one| match &one.definition {
            one if !one.writes.is_empty() => 0,
            one if one.is_last() => 2,
            _ => 1,
        });
        Ok(Self { root: Files::root(directory)?, arch, all })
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
        let files = done.files.iter().filter(|file| !self.root.join(file).exists());
        let mut missing: Vec<String> = files.map(|file| format!("there is no {file}")).collect();
        // What only has to be there needs no spec.
        if done.rules.is_empty() && !done.clean {
            return missing;
        }
        let Some(arch) = &self.arch else {
            missing.push("there is no arch.spec".to_owned());
            return missing;
        };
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
    pub fn ready(&self, name: &str, subject: Option<&str>) -> Result<&Architect> {
        let one = self.find(name)?;
        let named = one.definition.after.iter().map(|before| self.find(before));
        let mut before: Vec<&Architect> =
            named.filter(|it| it.is_ok() || !one.definition.is_last()).collect::<Result<_>>()?;
        if one.definition.is_last() {
            before.extend(self.all.iter().filter(|other| !other.definition.is_last()));
        }
        for before in before {
            let Definition { name: before, done, .. } = &before.definition.of(subject);
            let missing = self.missing(done);
            ensure!(missing.is_empty(), "`{before}` comes first: {}", missing.join("; "));
        }
        Ok(one)
    }

    /// All that `one` is told, of `subject` or of all the code.
    #[must_use]
    pub(crate) fn told(&self, one: &Architect, subject: Option<&Subject>) -> String {
        let Architect { definition: one, knows, .. } = one;
        let one = &one.of(subject.map(|subject| subject.directory.as_str()));
        let missing = self.missing(&one.done);
        let mut parts = vec![format!("# {}\n\n{}\n\n{}", one.name, one.about, one.brief.trim())];
        let root = self.root.display();
        parts.push(if one.reads.is_empty() {
            format!(
                "The repository is at `{root}`: give that as `directory` to each tool. You work with the tools of \
                 the MCP server `linter`, all of them. Read the code with them, and with nothing else: they know \
                 what is declared where, what uses what, and what the spec says."
            )
        } else {
            let reads = one.reads.iter().map(|it| format!("`{it}`")).collect::<Vec<_>>().join(", ");
            format!(
                "You do not look at the code: what you make is to follow from what is asked, and not from what there \
                 is. Of the repository at `{root}` you read {reads}, and nothing else; you use no tool of the MCP \
                 server `linter`, and no other way to see the code."
            )
        });
        parts.extend(subject.map(|subject| {
            let around = if one.reads.is_empty() {
                " Look anywhere else that helps you understand it."
            } else {
                ""
            };
            format!("Your subject is what is in `{}`: judge that.{around}", subject.directory)
        }));
        parts.push(one.ends());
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
            let missing = self.missing(&one.of(None).done);
            let state = match (one.writes.is_empty(), missing.is_empty()) {
                _ if one.is_last() => "sums up what the others said, last",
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
