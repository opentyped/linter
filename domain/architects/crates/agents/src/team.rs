use std::path;

use anyhow::{Context as _, Result, anyhow, ensure};
use arch::Accepted;
use include_dir::{Dir, include_dir};
use source::Cache;

use crate::{
    Architect, Definition, Done, Name, Path, Subject, Template, ordered,
    outside::{Repository, Spec},
};

/// The architects of a repository, in the order they work.
pub(crate) struct Team {
    /// The files of its repository.
    repository: Repository,
    spec: Option<Spec>,
    all: Vec<Architect>,
}

/// Those every program knows, and what they should know.
static AGENTS: Dir = include_dir!("$CARGO_MANIFEST_DIR/../../agents");
static SKILLS: Dir = include_dir!("$CARGO_MANIFEST_DIR/../../skills");

/// The one the file at `path` of `spec` is: its skills are in `skills`, beside the directory it is in.
fn own(spec: &Spec, path: &Path) -> Result<Architect> {
    let skills = path.parent().parent().join("skills");
    let skill = |name: &str| spec.read(&skills.join(&format!("{name}.md")));
    Architect::parse(&spec.read(path)?, skill).with_context(|| path.to_string())
}

impl Team {
    /// The one of the repository `directory` is in: those its spec names, and those every program knows
    /// that have no other's name. Downloads are kept in `cache`.
    ///
    /// # Errors
    ///
    /// When one does not read.
    pub(crate) fn of(directory: &path::Path, cache: &Cache) -> Result<Self> {
        let spec = Spec::find(directory, cache)?;
        let mut all = Vec::new();
        for (spec, path) in
            spec.iter().flat_map(|spec| spec.architects().iter().map(move |path| (spec, path)))
        {
            let one = own(spec, path)?;
            let name = &one.definition.name;
            let taken = all.iter().any(|other: &Architect| other.definition.name == *name);
            let refused = || anyhow!("another architect of the spec is called `{name}`");
            ensure!(!taken, refused().context(path.to_string()));
            all.push(one);
        }
        for file in AGENTS.files() {
            let one = Architect::known(file, &SKILLS)?;
            if !all.iter().any(|own: &Architect| own.definition.name == one.definition.name) {
                all.push(one);
            }
        }
        let all = ordered(all)?;
        Ok(Self { repository: Repository::of(directory)?, spec, all })
    }

    /// Each of them.
    #[must_use]
    pub(crate) fn all(&self) -> &[Architect] {
        &self.all
    }

    /// The one called `name`.
    ///
    /// # Errors
    ///
    /// When there is none.
    pub(crate) fn find(&self, name: &Name) -> Result<&Architect> {
        let found = self.all.iter().find(|one| one.definition.name == *name);
        found.with_context(|| format!("no architect is called `{name}`"))
    }

    /// What `done` asks for of `subject` and is not so.
    #[must_use]
    pub(crate) fn missing(&self, done: &Done, subject: &Subject) -> Vec<String> {
        if !done.is_held() {
            return Vec::new();
        }
        let files = done.files.iter().map(|file| Path::from(&*file.render(subject)));
        let files = files.filter(|file| !self.repository.has(file));
        let mut missing: Vec<String> = files.map(|file| format!("there is no {file}")).collect();
        // What only has to be there needs no spec.
        if done.rules.is_empty() && !done.clean {
            return missing;
        }
        let Some(spec) = &self.spec else {
            missing.push("there is no arch.spec".to_owned());
            return missing;
        };
        let rules = done.rules.iter().filter(|rule| !spec.checks(rule));
        missing.extend(rules.map(|rule| format!("nothing is checked with `{rule}`")));
        if done.clean {
            match spec.problems() {
                Ok(0) => {}
                Ok(found) => missing.push(format!("`check` finds {found}")),
                Err(why) => missing.push(why),
            }
        }
        missing
    }

    /// The one called `name`, when those it waits for are done.
    ///
    /// # Errors
    ///
    /// When there is none, or another comes first.
    pub(crate) fn ready(&self, name: &Name, subject: &Subject) -> Result<&Architect> {
        let one = self.find(name)?;
        let named = one.definition.after.iter().map(|before| self.find(before));
        let mut before: Vec<&Architect> =
            named.filter(|it| it.is_ok() || !one.definition.is_last()).collect::<Result<_>>()?;
        if one.definition.is_last() {
            before.extend(self.all.iter().filter(|other| !other.definition.is_last()));
        }
        for before in before {
            let Definition { name: before, done, .. } = &before.definition;
            let missing = self.missing(done, subject);
            ensure!(missing.is_empty(), "`{before}` comes first: {}", missing.join("; "));
        }
        Ok(one)
    }

    /// All that `one` is told, of `subject` or of all the code.
    #[must_use]
    pub(crate) fn told(&self, one: &Architect, subject: &Subject) -> String {
        let Architect { definition: one, knows } = one;
        let missing = self.missing(&one.done, subject);
        let brief = one.brief.render(subject);
        let mut parts = vec![format!("# {}\n\n{}\n\n{}", one.name, one.about, brief.trim())];
        let root = self.repository.root().display();
        parts.push(if one.reads.is_empty() {
            format!(
                "The repository is at `{root}`: give that as `directory` to each tool. You work with the tools of \
                 the MCP server `linter`, all of them. Read the code with them, and with nothing else: they know \
                 what is declared where, what uses what, and what the spec says."
            )
        } else {
            let reads = one.reads.iter().map(|it: &Template| format!("`{}`", it.render(subject)));
            let reads = reads.collect::<Vec<_>>().join(", ");
            format!(
                "You do not look at the code: what you make is to follow from what is asked, and not from what there \
                 is. Of the repository at `{root}` you read {reads}, and nothing else; you use no tool of the MCP \
                 server `linter`, and no other way to see the code."
            )
        });
        if let Subject::Directory(path) = subject {
            let around = if one.reads.is_empty() {
                " Look anywhere else that helps you understand it."
            } else {
                ""
            };
            parts.push(format!("Your subject is what is in `{path}`: judge that.{around}"));
        }
        parts.push(one.ends(subject));
        if !missing.is_empty() {
            parts.push(format!(
                "The linter says when it is done. Until then:\n\n- {}",
                missing.join("\n- ")
            ));
        } else if !one.writes.is_empty() {
            let well = "It is done, as far as the linter can tell: look whether it still is right.";
            parts.push(well.to_owned());
        }
        parts.extend(knows.iter().map(ToString::to_string));
        parts.join("\n\n")
    }

    /// Each on a line, whether its work holds, and else what is missing.
    ///
    /// # Errors
    ///
    /// When what is accepted does not read.
    pub(crate) fn says(&self) -> Result<Vec<String>> {
        let mut lines = Vec::new();
        for Architect { definition: one, .. } in &self.all {
            let missing = self.missing(&one.done, &Subject::Whole);
            let state = match (one.writes.is_empty(), missing.is_empty()) {
                _ if one.is_last() => "sums up what the others said, last",
                (true, _) => "says what is wrong",
                (_, true) => "holds",
                _ => "to do",
            };
            let after = one.after.iter().map(ToString::to_string).collect::<Vec<_>>().join(", ");
            let after = if after.is_empty() { after } else { format!(", after {after}") };
            lines.push(format!("{} ({state}{after}): {}", one.name, one.about));
            lines.extend(missing.iter().map(|missing| format!("  {missing}")));
        }
        let Some(spec) = &self.spec else { return Ok(lines) };
        let unasked = spec.running().iter().map(ToString::to_string).collect::<Vec<_>>().join(", ");
        if !unasked.is_empty() {
            lines.push(format!("not asked, as they run programs: {unasked}; `linter check` does"));
        }
        // It holds because somebody said that it may: who reads this is to know.
        let known = spec.accepted()?;
        if known > 0 {
            lines.push(format!(
                "{known} problems are accepted in {}, and still there",
                Accepted::FILE
            ));
        }
        Ok(lines)
    }
}
