//! Options for paged output and patch reads.
use crate::{Page, Project, Run, output::object_path};
use anyhow::{Context as _, Result};
use error::Error;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

type Renderer = fn(&serde_json::Value) -> String;

/// Read a diff without sending the entire patch to the agent.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Changes {
    /// Run to inspect.
    pub run: i64,
    /// One-based stage. Omit for all accepted stages.
    pub stage: Option<usize>,
    /// Single group or coordinator. Omit stage when using this.
    pub assignment: Option<String>,
    /// Return changed names and status only.
    #[serde(default)]
    pub summary: bool,
    /// Byte offset from the last response.
    pub offset: Option<u64>,
    /// Maximum bytes to return.
    pub limit: Option<usize>,
}

/// Read a page of a specific result, including a binary-capable Git patch.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
#[derive(Copy)]
pub struct ReadOutput {
    /// Output ID from the status or assignment brief.
    pub output: i64,
    /// Byte offset from the previous page.
    pub offset: Option<u64>,
    /// Maximum bytes to return.
    pub limit: Option<usize>,
}

impl Changes {
    /// Read all or part of the diff for one group, stage, or the entire run.
    ///
    /// # Errors
    /// Invalid selection or a missing Git snapshot.
    pub fn execute(&self, project: &Project) -> Result<Page> {
        let run = project.status(Some(self.run))?;
        let (base, result) = self.range(&run)?;
        project
            .git()?
            .changes(base, result)?
            .stream(self.summary, |src| Page::read(src, self.offset, self.limit))
    }
}
impl ReadOutput {
    /// Fetch one page of Markdown, structured evidence or a Git patch.
    ///
    /// # Errors
    /// Unknown output, invalid page or an unavailable object.
    pub fn execute(&self, project: &Project) -> Result<Page> {
        self.page(project, None)
    }

    /// Format structured results before paging. Patch offsets always refer to the original diff.
    ///
    /// # Errors
    /// The output is missing, altered or the requested range is invalid.
    pub fn rendered(&self, project: &Project, render: Renderer) -> Result<Page> {
        self.page(project, Some(render))
    }

    fn page(&self, project: &Project, render: Option<Renderer>) -> Result<Page> {
        let (kind, object) = crate::database::outputs::address(&project.db, self.output)?;
        if kind == "patch" {
            return self.patch(project, &object);
        }
        let mut page = if let Some(render) = render {
            let value = crate::Artifact::verified_json(&project.root, &object, &kind)?;
            let text = Self::content(&kind, value, render);
            Page::read(&mut text.as_bytes(), self.offset, self.limit)?
        } else {
            Page::file(&object_path(&project.root, &object)?, self.offset, self.limit)?
        };
        page.kind = (kind == "text").then_some(kind);
        Ok(page)
    }

    // Markdown can itself be valid JSON. Preserve it exactly, including its whitespace.
    fn content(kind: &str, value: serde_json::Value, render: Renderer) -> String {
        match value {
            serde_json::Value::String(raw) if kind == "text" => raw,
            value => render(&value),
        }
    }

    fn patch(&self, project: &Project, object: &str) -> Result<Page> {
        let (base, result) = object.split_once("..").context("invalid patch reference")?;
        project
            .git()?
            .changes(base, result)?
            .stream(false, |src| Page::read(src, self.offset, self.limit))
    }
}

impl Changes {
    fn range<'a>(&self, run: &'a Run) -> Result<(&'a str, &'a str)> {
        match (&self.assignment, self.stage) {
            (Some(_), Some(_)) => {
                Err(Error::invalid_argument("choose a stage or assignment").into())
            }
            (Some(id), None) => run.assignment_range(id),
            (None, Some(position)) => run.stage_range(position),
            (None, None) => {
                let head = run.stages.iter().rev().find_map(|s| s.snapshot.as_deref());
                Ok((&run.baseline, head.unwrap_or(&run.baseline)))
            }
        }
    }
}
