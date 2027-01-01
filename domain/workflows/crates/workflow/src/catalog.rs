//! Effective catalog for a single checkout, including project overrides.
use crate::{Definition, Skill, Task, Workflow, paths::identifier};
use anyhow::{Context as _, Result, ensure};
use error::Error;
use include_dir::{Dir, include_dir};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;
use store::ranking::{Query, Ranker, Record};

pub(crate) const EXPECTED_KIND: &str = "expected skill, task or workflow";

pub(super) fn validate_kind(kind: Option<&str>) -> Result<()> {
    ensure!(
        matches!(kind, None | Some("skill" | "task" | "workflow")),
        Error::invalid_argument("unknown catalog kind: choose skill, task or workflow")
            .field("kind", EXPECTED_KIND)
    );
    Ok(())
}

/// The editable part of the catalog.
#[derive(Default, Clone, Debug, Serialize, Deserialize, utoipa::ToSchema)]
pub struct Catalog {
    /// Grouped by ID prefix.
    pub skills: Vec<Skill>,
    /// Refer to skills by ID.
    pub tasks: Vec<Task>,
    /// Refer to tasks by ID.
    pub workflows: Vec<Workflow>,
    /// Storage origin by kind and ID, for example "skill/process/review".
    pub origins: BTreeMap<String, Origin>,
}

#[derive(Serialize)]
struct Summary<'a> {
    kind: &'a str,
    id: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    title: Option<&'a str>,
    description: &'a str,
    #[serde(skip_serializing_if = "<[String]>::is_empty")]
    tags: &'a [String],
}

/// How a definition entered the current checkout.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "lowercase")]
#[schema(as=CatalogOrigin)]
pub enum Origin {
    /// Compiled into Stopslop. Cannot be deleted.
    Builtin,
    /// Replaces a complete built-in definition.
    Override,
    /// Exists only in this project.
    Project,
}

impl Catalog {
    /// Origin and repository-relative file for a catalog entry. Built-ins have no project file.
    ///
    /// # Errors
    /// The kind or ID is invalid, or the entry is missing.
    pub fn source(&self, kind: &str, id: &str) -> Result<(Origin, Option<String>)> {
        let path = path(kind, id)?;
        let origin = self.origin(kind, id).with_context(|| missing(kind, id))?;
        Ok((origin, (origin != Origin::Builtin).then_some(path)))
    }

    pub(crate) fn origin(&self, kind: &str, id: &str) -> Option<Origin> {
        self.origins.get(&format!("{kind}/{id}")).copied()
    }

    pub(crate) fn validate(&self) -> Result<()> {
        let skills: BTreeSet<_> = self.skills.iter().map(|s| s.id.as_str()).collect();
        for skill in &self.skills {
            skill.validate()?;
        }
        for &tag in Skill::TAGS {
            let mut members = self.skills.iter().filter(|s| s.tags.iter().any(|t| t == tag));
            ensure!(
                members.nth(1).is_some(),
                Error::invalid_argument(format!("the {tag} domain needs at least two skills"))
                    .field("tags", format!("assign {tag} to another skill before removing it"))
            );
        }
        for task in &self.tasks {
            task.validate(&skills)?;
        }
        for workflow in &self.workflows {
            workflow.validate(&self.tasks)?;
        }
        Ok(())
    }

    pub(crate) fn workflow(&self, id: &str) -> Result<&Workflow> {
        self.workflows
            .iter()
            .find(|flow| flow.id == id)
            .with_context(|| Error::not_found(format!("unknown workflow {id}")))
    }

    pub(crate) fn insert(&mut self, definition: Definition, origin: Origin) {
        let (kind, id) = definition.key();
        let key = format!("{kind}/{id}");
        let origin = if origin == Origin::Project && self.origins.contains_key(&key) {
            Origin::Override
        } else {
            origin
        };
        self.origins.insert(key, origin);
        match definition {
            Definition::Skill(s) => replace(&mut self.skills, s, |s| &s.id),
            Definition::Task(t) => replace(&mut self.tasks, t, |t| &t.id),
            Definition::Workflow(w) => replace(&mut self.workflows, w, |w| &w.id),
        }
    }

    /// Return a complete entry or concise descriptions for a picker.
    ///
    /// # Errors
    /// An invalid kind, ID or missing entry.
    pub fn inspect(&self, kind: Option<&str>, id: Option<&str>) -> Result<Value> {
        validate_kind(kind)?;
        if let Some(id) = id {
            let kind = kind.with_context(|| {
                Error::invalid_argument("supply kind with id").field("kind", "required with id")
            })?;
            return self.definition(kind, id);
        }
        let skills = self.skills.iter().map(CatalogEntry::summary);
        let tasks = self.tasks.iter().map(CatalogEntry::summary);
        let workflows = self.workflows.iter().map(CatalogEntry::summary);
        let entries: Vec<_> = skills
            .chain(tasks)
            .chain(workflows)
            .filter(|entry| kind.is_none_or(|k| k == entry.kind))
            .collect();
        serde_json::to_value(entries)
            .context(Error::internal("could not serialize catalog summaries"))
    }

    /// Full records, including descriptions of task outputs and group objectives.
    #[must_use]
    pub fn records(&self) -> Vec<Record<Value>> {
        let skills = self.skills.iter().map(Skill::record);
        let tasks = self.tasks.iter().map(Task::record);
        let flows = self.workflows.iter().map(Workflow::record);
        skills.chain(tasks).chain(flows).collect()
    }

    /// Search all definitions or limit results to one kind.
    ///
    /// # Errors
    /// Invalid kind, encoder failure or inconsistent cache.
    pub fn search(&self, ranker: &Ranker, query: &Query<'_>, kind: Option<&str>) -> Result<Value> {
        validate_kind(kind)?;
        let records = self
            .records()
            .into_iter()
            .filter(|item| kind.is_none_or(|k| item.metadata["kind"] == k))
            .collect();
        Ok(serde_json::to_value(ranker.search(query, records)?)?)
    }

    /// List all skills with one exact tag, or rank just those skills for a query.
    ///
    /// # Errors
    /// Invalid tag, incompatible kind, encoder failure or inconsistent cache.
    pub fn search_tag(
        &self,
        kind: Option<&str>,
        tag: &str,
        ranking: Option<(&Ranker, &Query<'_>)>,
    ) -> Result<Value> {
        ensure!(
            matches!(kind, None | Some("skill")),
            Error::invalid_argument("only skills have tags")
                .field("kind", "use skill or omit kind")
        );
        let tag = tag.trim().to_ascii_lowercase();
        ensure!(
            Skill::TAGS.contains(&tag.as_str()),
            Error::invalid_argument("unknown skill domain").field("tag", Skill::tag_choices())
        );
        let records =
            self.skills.iter().filter(|skill| skill.tags.contains(&tag)).map(Skill::record);
        if let Some((ranker, query)) = ranking {
            return Ok(serde_json::to_value(ranker.search(query, records.collect())?)?);
        }
        let matches: Vec<_> = records
            .map(|mut record| {
                record.metadata["excerpt"] = json!(tag);
                record.metadata
            })
            .collect();
        Ok(json!({"ranking":"tag", "matches":matches}))
    }

    fn definition(&self, kind: &str, id: &str) -> Result<Value> {
        identifier("id", id, if kind == "workflow" { 1 } else { 2 })?;
        let entry = match kind {
            "skill" => self.skills.iter().find(|s| s.id == id).map(serde_json::to_value),
            "task" => self.tasks.iter().find(|t| t.id == id).map(serde_json::to_value),
            _ => self.workflows.iter().find(|w| w.id == id).map(serde_json::to_value),
        };
        entry
            .with_context(|| missing(kind, id))?
            .context(Error::internal("could not serialize catalog definition"))
    }
}

impl<'a> Summary<'a> {
    fn new(kind: &'a str, id: &'a str, description: &'a str) -> Self {
        Self { kind, id, title: None, description, tags: &[] }
    }
}

trait CatalogEntry {
    fn summary(&self) -> Summary<'_>;
    fn record(&self) -> Record<Value>;
}

impl CatalogEntry for Skill {
    fn summary(&self) -> Summary<'_> {
        let title = self.title.as_deref();
        let description = self
            .description
            .as_deref()
            .or(title)
            .unwrap_or_else(|| self.body.lines().next().unwrap_or_default());
        Summary { kind: "skill", id: &self.id, title, description, tags: &self.tags }
    }

    fn record(&self) -> Record<Value> {
        let (heading, rest) = self.body.split_once('\n').unwrap_or((&self.body, ""));
        let title = self.title.as_deref().unwrap_or_else(|| heading.trim_start_matches('#').trim());
        let instructions = if self.title.is_some() { &self.body } else { rest };
        let mut body = match &self.description {
            Some(description) => format!("{description}\n\n{instructions}"),
            None => instructions.to_owned(),
        };
        if !self.tags.is_empty() {
            body.push_str("\n\n");
            body.push_str(&self.tags.join(" "));
        }
        let mut record = searchable("skill", &self.id, title, body, &[]);
        if self.title.is_some() || self.description.is_some() {
            record.metadata = json!(self.summary());
        } else if !self.tags.is_empty() {
            record.metadata["tags"] = json!(self.tags);
        }
        record
    }
}

impl CatalogEntry for Task {
    fn summary(&self) -> Summary<'_> {
        Summary::new("task", &self.id, &self.description)
    }

    fn record(&self) -> Record<Value> {
        let mut lines = vec![
            self.when.clone(),
            self.instructions.clone(),
            self.done.clone(),
            self.example.clone(),
        ];
        lines.extend(self.title.iter().cloned());
        lines.extend(self.outputs.iter().map(|(name, out)| format!("{name} {}", out.description)));
        searchable("task", &self.id, &self.description, lines.join("\n\n"), &self.skills)
    }
}

impl CatalogEntry for Workflow {
    fn summary(&self) -> Summary<'_> {
        Summary::new("workflow", &self.id, &self.description)
    }

    fn record(&self) -> Record<Value> {
        let mut lines = Vec::new();
        for stage in &self.stages {
            lines.extend(stage.heading.title.iter().chain(&stage.heading.description).cloned());
            for group in &stage.groups {
                let tasks =
                    group.tasks.iter().map(crate::TaskRef::id).collect::<Vec<_>>().join(", ");
                lines.push(format!(
                    "{} · {} · {} · {tasks}",
                    stage.name, group.name, group.objective
                ));
            }
        }
        searchable("workflow", &self.id, &self.description, lines.join("\n\n"), &[])
    }
}

fn replace<T>(items: &mut Vec<T>, item: T, id: impl Fn(&T) -> &str) {
    match items.binary_search_by(|i| id(i).cmp(id(&item))) {
        Ok(pos) => items[pos] = item,
        Err(pos) => items.insert(pos, item),
    }
}

fn searchable(kind: &str, id: &str, title: &str, body: String, skills: &[String]) -> Record<Value> {
    let title = text::flat(title);
    let description: String = title.chars().take(260).collect();
    let mut metadata = json!(Summary::new(kind, id, &description));
    if !skills.is_empty() {
        metadata["skills"] = json!(skills);
    }
    Record { id: id.to_owned(), title, body, metadata }
}

static SOURCE: Dir = include_dir!("$CARGO_MANIFEST_DIR/../../workflow");

pub(super) fn missing(kind: &str, id: &str) -> Error {
    Error::not_found(format!("unknown {kind} {id}"))
}

pub(crate) fn path(kind: &str, id: &str) -> Result<String> {
    validate_kind(Some(kind))?;
    identifier("id", id, if kind == "workflow" { 1 } else { 2 })?;
    Ok(format!(".stopslop/{kind}s/{id}.yml"))
}

fn bundled(dir: &Dir<'_>, catalog: &mut Catalog) -> Result<()> {
    for sub in dir.dirs() {
        bundled(sub, catalog)?;
    }
    for file in dir.files() {
        let path = file.path().to_str().context("invalid bundled path")?;
        if let Some(yaml) = path.strip_suffix(".yml") {
            let text = file.contents_utf8().context("invalid bundled text")?;
            catalog.insert(Definition::bundled(yaml, text)?, Origin::Builtin);
        }
    }
    Ok(())
}

impl Catalog {
    /// Compiled defaults. Removing an override always restores this entry.
    ///
    /// # Errors
    /// An embedded definition or reference is invalid.
    pub fn builtin() -> Result<&'static Self> {
        static DEFAULTS: OnceLock<Catalog> = OnceLock::new();
        if let Some(catalog) = DEFAULTS.get() {
            return Ok(catalog);
        }
        let mut catalog = Self::default();
        bundled(&SOURCE, &mut catalog)?;
        catalog.validate()?;
        Ok(DEFAULTS.get_or_init(|| catalog))
    }

    pub(crate) fn lessons(&self, task: &Task, context: crate::Context) -> Result<Vec<Skill>> {
        let mut lessons: Vec<Skill> = task
            .skills
            .iter()
            .map(|id| {
                self.skills
                    .iter()
                    .find(|skill| &skill.id == id)
                    .cloned()
                    .with_context(|| Error::failed_precondition(format!("missing skill {id}")))
            })
            .collect::<Result<_>>()?;
        if context == crate::Context::Project {
            lessons.extend(
                self.skills.iter().filter(|s| s.preload && !task.skills.contains(&s.id)).cloned(),
            );
        }
        Ok(lessons)
    }
}
