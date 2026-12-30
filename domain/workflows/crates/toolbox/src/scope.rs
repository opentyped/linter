//! Project selection is separate from permission to use an assignment checkout.
use crate::{Tool, delegation::Access, input::PROPERTIES};
use anyhow::{Result, ensure};
use error::Error;
use serde_json::{Map, Value, json};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::{Mutex, PoisonError},
};
use workflow::{Project, Question};

const DIRECTORY: &str = "directory";
const ASSIGNMENT: &str = Question::ASSIGNMENT;
const WHERE: &str = "Absolute path to the repository or a directory in it.";

/// In anywhere mode remember only the owning project. Never cache checkout paths or permissions.
pub(super) struct Projects {
    fixed: Option<PathBuf>,
    pub(super) assignment: Option<String>,
    owners: Mutex<BTreeMap<String, Option<PathBuf>>>,
}

impl Projects {
    pub(super) const fn new(fixed: Option<PathBuf>) -> Self {
        Self { fixed, assignment: None, owners: Mutex::new(BTreeMap::new()) }
    }

    pub(super) fn access(&self) -> Result<Option<Access>> {
        let Some(id) = &self.assignment else { return Ok(None) };
        let project = Project::open(&self.directory(&mut Map::new())?)?;
        let delegate = Question::delegate(&project, id)?;
        Ok(Some(Access {
            coordinator: delegate.coordinator(),
            checkout: delegate.checkout,
            writable: delegate.writable,
        }))
    }

    pub(super) fn describe(&self, mut tool: Tool, scoped: bool) -> Tool {
        match (&self.assignment, scoped) {
            (Some(id), _) => crate::delegation::describe(tool, id),
            (None, true) => {
                self.checkout_schema(&mut tool);
                tool
            }
            (None, false) if self.fixed.is_none() => tool.with(DIRECTORY, WHERE),
            (None, false) => tool,
        }
    }

    fn checkout_schema(&self, tool: &mut Tool) {
        let properties = &mut tool.takes[PROPERTIES];
        properties[ASSIGNMENT] = json!({
            "type": "string", "minLength": 1,
            (Tool::DESCRIPTION): "Use the claimed assignment's checkout. Pass its ID from workflow_claim or workflow_brief in this session. Omit directory."
        });
        if self.fixed.is_none() {
            properties[DIRECTORY] = json!({"type": "string", (Tool::DESCRIPTION): WHERE});
            tool.takes.insert(
                "oneOf".into(),
                json!([{"required": [DIRECTORY]}, {"required": [ASSIGNMENT]}]),
            );
        }
    }

    pub(super) fn directory(&self, arguments: &mut Map<String, Value>) -> error::Result<PathBuf> {
        match (&self.fixed, arguments.remove(DIRECTORY)) {
            (Some(directory), None) => Ok(directory.clone()),
            (None, Some(Value::String(path))) if Path::new(&path).is_absolute() => Ok(path.into()),
            (Some(_), Some(_)) => Err(Error::permission_denied("directory is fixed by the server")),
            (None, Some(_)) => Err(Error::invalid_argument("`directory` must be an absolute path")),
            (None, None) => {
                Err(Error::invalid_argument("which repository? `directory` is its absolute path"))
            }
        }
    }

    pub(super) fn select(
        &self,
        arguments: &mut Map<String, Value>,
        scoped: bool,
    ) -> error::Result<(PathBuf, Option<String>)> {
        match (&self.assignment, scoped && arguments.contains_key(ASSIGNMENT)) {
            (Some(id), override_id) => {
                let directory = self.directory(arguments)?;
                if override_id && arguments.remove(ASSIGNMENT).is_some_and(|value| value != *id) {
                    return Err(Error::permission_denied("assignment is fixed by the server"));
                }
                Ok((directory, Some(id.clone())))
            }
            (None, true) => {
                let id = requested_assignment(arguments)?;
                Ok((self.owner(&id)?, Some(id)))
            }
            (None, false) => Ok((self.directory(arguments)?, None)),
        }
    }

    fn owner(&self, id: &str) -> error::Result<PathBuf> {
        if let Some(directory) = &self.fixed {
            return Ok(directory.clone());
        }
        let owners = self.owners.lock().unwrap_or_else(PoisonError::into_inner);
        owners
            .get(id)
            .ok_or_else(|| {
                Error::failed_precondition(
                    "use workflow_claim or workflow_brief with the project directory first",
                )
            })?
            .clone()
            .ok_or_else(|| Error::failed_precondition("assignment ID belongs to multiple projects"))
    }

    pub(super) fn remember(&self, root: PathBuf, assignment: &str) {
        if self.fixed.is_none() {
            let mut owners = self.owners.lock().unwrap_or_else(PoisonError::into_inner);
            owners
                .entry(assignment.to_owned())
                .and_modify(|owner| {
                    if owner.as_ref() != Some(&root) {
                        *owner = None;
                    }
                })
                .or_insert(Some(root));
        }
    }
}

fn requested_assignment(arguments: &mut Map<String, Value>) -> error::Result<String> {
    if arguments.contains_key(DIRECTORY) {
        return Err(Error::invalid_argument("choose either assignment or directory").at(ASSIGNMENT));
    }
    match arguments.remove(ASSIGNMENT) {
        Some(Value::String(id)) if id.trim().is_empty() => {
            Err(Error::invalid_argument("expected an assignment ID").at(ASSIGNMENT))
        }
        Some(Value::String(id)) => Ok(id),
        _ => Err(Error::invalid_argument("expected an assignment ID string").at(ASSIGNMENT)),
    }
}

/// The journal belongs to the caller's project even when the operation uses a checkout.
pub(super) struct Scope<'a> {
    pub directory: &'a Path,
    pub assignment: Option<&'a str>,
}

impl Scope<'_> {
    pub(super) fn resolve(&self, write: bool) -> Result<PathBuf> {
        let Some(id) = self.assignment else { return Ok(self.directory.to_owned()) };
        Ok(Project::open(self.directory)?.working_directory(id, write)?.0)
    }

    /// The run ID comes from the owning project, never a request field or the checkout's database.
    pub(super) fn notes(&self, write: bool) -> Result<(PathBuf, Option<i64>)> {
        if write && let Some(id) = self.assignment {
            let project = Project::open(self.directory)?;
            let (checkout, run) = project.working_directory(id, true)?;
            return Ok((checkout, Some(run)));
        }
        Ok((workflow::root(&self.resolve(write)?)?, None))
    }
}

/// Explicit assignment calls already resolved the writer. Directory calls must prove ownership.
pub(super) fn write_run(root: &Path, authorized: Option<i64>) -> Result<Option<i64>> {
    match authorized {
        Some(_) => Ok(authorized),
        None => workflow::writer_run(root),
    }
}

/// The store calls this only for new or changed links. A checkout has no run history of its own.
pub(super) fn check_link(root: &Path, run: Option<i64>, id: i64) -> Result<()> {
    if let Some(run) = run {
        ensure!(
            run == id,
            Error::invalid_argument("workflow_id must match the assignment's run")
                .at(store::WORKFLOW_ID)
        );
    } else {
        Project::open(root)?.status(Some(id))?;
    }
    Ok(())
}
