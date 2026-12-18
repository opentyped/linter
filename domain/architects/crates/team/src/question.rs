use std::path;

use anyhow::{Result, ensure};
use clap::Subcommand;
use schemars::JsonSchema;
use serde::Deserialize;
use source::Cache;

use crate::{
    Architect, Brief, Plan, Refusal, Roster, Subject, Team,
    architect::{Name, Status},
    index::Index,
    repository::Repository,
    spec::Spec,
};

/// What can be asked of the architects: by an agent, each as a tool, and by a person, each as a command.
#[derive(Clone, Debug, Deserialize, JsonSchema, Subcommand)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Question {
    /// List the architects: agents that each judge one thing of an architecture, in the order they work, and
    /// whose work holds. The linter says so, and not who did it.
    #[command(name = "list")]
    Architects {},
    /// Say how to have the architects judge this repository: which agents to start, in which order, each told
    /// by `architect`, and who writes the report. Ask this first.
    Plan {},
    /// Say all that one of them is told: what to do, with what, and when it is done. Give it to an agent of
    /// its own. Refused while one before it is not done. A new look begins: what it noted before, of its subject,
    /// is forgotten.
    #[command(name = "told")]
    Architect {
        /// What it is called.
        name: String,
        /// The directory it is to judge; all of the code without one. It may look anywhere to understand it.
        #[serde(default)]
        #[arg(long)]
        subject: Option<String>,
    },
}

impl Question {
    /// The answer, for the repository `directory` is in. Downloads are kept in `cache`.
    ///
    /// # Errors
    ///
    /// When it is refused, or the code or the spec does not read.
    pub fn answer(&self, directory: &path::Path, cache: &Cache) -> Result<String> {
        let spec = Spec::find(directory, cache)?;
        let (team, repository) = (Team::of(spec.as_ref())?, Repository::of(directory)?);
        let spec = spec.as_ref();
        match self {
            Self::Architects {} => Ok(Roster::of(&team, &repository, spec)?.to_string()),
            Self::Plan {} => Ok(Plan::of(&team, &repository, spec).to_string()),
            Self::Architect { name, subject } => {
                let index = Index::open(directory, cache)?;
                let subject = subject_in(&index, subject.as_deref())?;
                let one = team.get(&Name::from(name.clone()))?;
                let brief = tell(&team, one, &subject, &repository, spec)?;
                // Who looks again says it again: what it noted before, there, is forgotten.
                index.forget(&one.name, &subject)?;
                Ok(brief)
            }
        }
    }
}

/// The subject at `path`, from the root: all of the code without one.
///
/// # Errors
///
/// When it is a directory with no code in it.
fn subject_in(index: &Index, path: Option<&str>) -> Result<Subject> {
    let subject = Subject::of(path);
    if let Subject::Directory(path) = &subject {
        ensure!(index.has_code(path)?, Refusal::NoCode(path.clone()));
    }
    Ok(subject)
}

/// All that `one` of `team` is told of `subject`, in `repository` and by `spec`.
///
/// # Errors
///
/// While one it comes after does not hold.
fn tell(
    team: &Team,
    one: &Architect,
    subject: &Subject,
    repository: &Repository,
    spec: Option<&Spec>,
) -> Result<String, Refusal> {
    let status = |one: &Architect| one.role.status(subject, repository, spec);
    for before in team.find_before(one) {
        if let Status::ToDo(lacks) = status(before) {
            return Err(Refusal::NotYet(before.name.clone(), lacks));
        }
    }
    let root = repository.root();
    Ok(Brief { architect: one, subject, status: status(one), root }.to_string())
}
