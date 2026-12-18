use std::path;

use anyhow::Result;
use arch::Accepted;
use include_dir::{Dir, include_dir};
use source::Cache;

use crate::{
    Architect, Defect, Name, Path, Refusal, Status, Subject,
    architect::{Phase, Waits},
    ordered,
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
fn own(spec: &Spec, path: &Path) -> Result<Architect, Refusal> {
    let skills = path.parent().parent().join("skills");
    let skill = |name: &str| spec.read(&skills.join(&format!("{name}.md")));
    let invalid = |defect| Refusal::Invalid(path.clone(), defect);
    let text = spec.read(path).map_err(|error| invalid(Defect::Unreadable(error)))?;
    Architect::read(&text, skill).map_err(invalid)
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
            let name = &one.name;
            if all.iter().any(|other: &Architect| other.name == *name) {
                return Err(Refusal::Invalid(path.clone(), Defect::Taken(name.clone())).into());
            }
            all.push(one);
        }
        for file in AGENTS.files() {
            let one = Architect::known(file, &SKILLS)?;
            if !all.iter().any(|own: &Architect| own.name == one.name) {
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
    pub(crate) fn find(&self, name: &Name) -> Result<&Architect, Refusal> {
        let found = self.all.iter().find(|one| one.name == *name);
        found.ok_or_else(|| Refusal::Nobody(name.clone()))
    }

    /// Whether the work of `one` holds, of `subject`.
    pub(crate) fn status(&self, one: &Architect, subject: &Subject) -> Status {
        one.role.status(subject, &self.repository, self.spec.as_ref())
    }

    /// The one called `name`, when those it waits for are done.
    ///
    /// # Errors
    ///
    /// When there is none, or another comes first.
    pub(crate) fn ready(&self, name: &Name, subject: &Subject) -> Result<&Architect, Refusal> {
        let one = self.find(name)?;
        let before: Vec<&Architect> = match &one.waits {
            Waits::All => self.all.iter().filter(|other| other.waits != Waits::All).collect(),
            Waits::On(names) => {
                names.iter().map(|before| self.find(before)).collect::<Result<_, _>>()?
            }
        };
        for before in before {
            if let Status::ToDo(lacks) = self.status(before, subject) {
                return Err(Refusal::NotYet(before.name.clone(), lacks));
            }
        }
        Ok(one)
    }

    /// All that `one` is told, of `subject` or of all the code.
    #[must_use]
    pub(crate) fn told(&self, one: &Architect, subject: &Subject) -> String {
        let status = self.status(one, subject);
        let task = one.task.render(subject);
        let mut parts = vec![format!("# {}\n\n{}\n\n{}", one.name, one.purpose, task.trim())];
        let sight = one.role.sight();
        parts.push(sight.describe(subject, self.repository.root()));
        if let Subject::Directory(path) = subject {
            parts.push(sight.subject(path));
        }
        parts.push(one.role.ending(&one.name, subject));
        if let Status::ToDo(lacks) = &status {
            let lacks = lacks.iter().map(ToString::to_string).collect::<Vec<_>>();
            parts.push(format!(
                "The linter says when it is done. Until then:\n\n- {}",
                lacks.join("\n- ")
            ));
        } else if one.role.phase() == Phase::Writing {
            let well = "It is done, as far as the linter can tell: look whether it still is right.";
            parts.push(well.to_owned());
        }
        parts.extend(one.skills.iter().map(ToString::to_string));
        parts.join("\n\n")
    }

    /// Each on a line, whether its work holds, and else what is missing.
    ///
    /// # Errors
    ///
    /// When what is accepted does not read.
    pub(crate) fn says(&self) -> Result<Vec<String>> {
        let mut lines = Vec::new();
        for one in &self.all {
            let status = self.status(one, &Subject::Whole);
            let state = one.role.state(&status);
            let after = one.waits.to_string();
            let after = if after.is_empty() { after } else { format!(", after {after}") };
            lines.push(format!("{} ({state}{after}): {}", one.name, one.purpose));
            lines.extend(status.lacks().iter().map(|lack| format!("  {lack}")));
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
