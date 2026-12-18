use std::path;

use anyhow::{Result, ensure};
use clap::Subcommand;
use schemars::JsonSchema;
use serde::Deserialize;
use source::Cache;

use crate::{
    Architect, Brief, Plan, Refusal, Roster, Subject, Team,
    architect::{Defect, Name, Status},
    builtin,
    index::Index,
    repository::{Path, Repository},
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
        let (repository, spec, team) = open(directory, cache)?;
        let spec = spec.as_ref();
        let (name, subject) = match self {
            Self::Architects {} => return Ok(Roster::of(&team, &repository, spec)?.to_string()),
            Self::Plan {} => return Ok(Plan::of(&team, &repository, spec).to_string()),
            Self::Architect { name, subject } => (name, subject),
        };
        let index = Index::open(directory, cache)?;
        let subject = Subject::of(subject.as_deref());
        if let Subject::Directory(path) = &subject {
            ensure!(index.has_code(path)?, Refusal::NoCode(path.clone()));
        }
        let one = team.get(&Name::from(name.clone()))?;
        let status = |one: &Architect| one.role.status(&subject, &repository, spec);
        for before in team.find_before(one) {
            if let Status::ToDo(lacks) = status(before) {
                return Err(Refusal::NotYet(before.name.clone(), lacks).into());
            }
        }
        // Who looks again says it again: what it noted before, there, is forgotten.
        index.forget(&one.name, &subject)?;
        let root = repository.root();
        Ok(Brief { architect: one, subject: &subject, status: status(one), root }.to_string())
    }
}

/// The names of the architects of the repository `directory` is in, in the order they work: what they noted is
/// shown so. Downloads are kept in `cache`.
///
/// # Errors
///
/// When one is refused, or the spec does not read.
pub fn order(directory: &path::Path, cache: &Cache) -> Result<Vec<Name>> {
    let (_, _, team) = open(directory, cache)?;
    Ok(team.iter().map(|one| one.name.clone()).collect())
}

/// The repository `directory` is in, the spec found from there, and its team.
fn open(directory: &path::Path, cache: &Cache) -> Result<(Repository, Option<Spec>, Team)> {
    let spec = Spec::find(directory, cache)?;
    let team = Team::assemble(architects(spec.as_ref())?, builtin::team()?)?;
    Ok((Repository::of(directory)?, spec, team))
}

/// Those `spec` names, as it names them: none without one.
fn architects(spec: Option<&Spec>) -> Result<Vec<Architect>, Refusal> {
    let Some(spec) = spec else { return Ok(Vec::new()) };
    let mut all: Vec<Architect> = Vec::new();
    for path in spec.architects() {
        let one = architect(spec, path)?;
        if all.iter().any(|other| other.name == one.name) {
            return Err(Refusal::Invalid(path.clone(), Defect::Taken(one.name)));
        }
        all.push(one);
    }
    Ok(all)
}

/// The architect of the file at `path` that `spec` names: its skills are beside the directory it is in, in
/// `skills`.
fn architect(spec: &Spec, path: &Path) -> Result<Architect, Refusal> {
    let skills = path.parent().parent().join("skills");
    let skill = |name: &str| spec.read(&skills.join(&format!("{name}.md")));
    let invalid = |defect| Refusal::Invalid(path.clone(), defect);
    let text = spec.read(path).map_err(|error| invalid(Defect::Unreadable(error)))?;
    Architect::read(&text, skill).map_err(invalid)
}
