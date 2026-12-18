use std::path;

use anyhow::Result;
use source::Cache;

use crate::{
    Architect, Defect, Name, Path, Refusal, Status, Subject,
    architect::Waits,
    builtin, ordered,
    outside::{Repository, Spec},
};

/// The architects of a repository, in the order they work.
pub(crate) struct Team {
    /// The files of its repository.
    repository: Repository,
    spec: Option<Spec>,
    all: Vec<Architect>,
}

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
        for one in builtin::team()? {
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

    /// The files of its repository.
    pub(crate) const fn repository(&self) -> &Repository {
        &self.repository
    }

    /// The spec in force, if there is one.
    pub(crate) const fn spec(&self) -> Option<&Spec> {
        self.spec.as_ref()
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
}
