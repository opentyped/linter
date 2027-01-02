//! Validate and publish project definitions as whole YAML files.
use crate::{Catalog, Definition, Kind, Origin, catalog::path};
use anyhow::{Context as _, Result, ensure};
use error::Error;
use serde_json::{Value, json};
use std::path::Path;
use store::resources::{self, Resource};
const KINDS: [&str; 3] = ["skill", "task", "workflow"];

/// The workflow editor uses these released IDs to preview and validate a draft.
/// These settings are read-only and do not belong to an editable task or workflow.
#[derive(serde::Serialize, utoipa::ToSchema)]
pub struct CatalogBindings {
    /// Automatically appended when a stage has parallel groups.
    pub lead_review: String,
    /// Requires a blind group.
    pub independent: String,
    /// Owner decision after a proposal.
    pub consent: String,
    /// A Goal draft always requires an explicit decision.
    pub draft_goal: String,
    /// A policy proposal may allow conditional approval.
    pub propose_policy: String,
    /// Workflows with a read-only review mode.
    pub review: Vec<String>,
}

impl CatalogBindings {
    /// Identify tasks and workflows with special behavior in the editor.
    ///
    /// # Errors
    /// The release is missing a required task or has invalid definitions.
    pub fn load() -> Result<Self> {
        let catalog = Catalog::builtin()?;
        let bound = |matches: fn(&crate::Task) -> bool| {
            catalog
                .workflows
                .iter()
                .flat_map(crate::Workflow::tasks)
                .find(|id| crate::Task::find(&catalog.tasks, id).is_ok_and(matches))
                .context("missing task for the workflow editor")
        };
        Ok(Self {
            lead_review: crate::task::Tasks(&catalog.tasks).lead()?.into(),
            independent: crate::Workflow::independent(
                &catalog.workflows,
                crate::task::Tasks(&catalog.tasks),
            )
            .context("missing independent design")?
            .into(),
            consent: bound(crate::Task::approval)?.into(),
            draft_goal: bound(|task| {
                task.produces("goal", Kind::Text) && task.produces("drafts", Kind::Data)
            })?
            .into(),
            propose_policy: bound(|task| task.produces(crate::task::POLICY_OUTPUT, Kind::Data))?
                .into(),
            review: catalog
                .workflows
                .iter()
                .filter(|f| f.review(&catalog.tasks).is_some())
                .map(|f| f.id.clone())
                .collect(),
        })
    }
}

/// The installed catalog and the files that override it in one checkout.
pub struct Library<'a> {
    pub(crate) root: &'a Path,
}
impl Library<'_> {
    /// Only a shipped contract may authorize protected outputs.
    pub(crate) fn released() -> Result<crate::task::Tasks<'static>> {
        Ok(crate::task::Tasks(&Catalog::builtin()?.tasks))
    }

    fn overlay(&self, except: Option<&str>) -> Result<Catalog> {
        let mut catalog = Catalog::builtin()?.clone();
        for kind in KINDS {
            self.load(kind, except, &mut catalog)?;
        }
        Ok(catalog)
    }

    fn load(&self, kind: &str, except: Option<&str>, catalog: &mut Catalog) -> Result<()> {
        let folder = format!(".stopslop/{kind}s");
        for id in resources::names(self.root, &folder, ".yml", true)? {
            let relative = path(kind, &id)?;
            if Some(relative.as_str()) == except {
                continue;
            }
            let file = Resource::open(self.root, &relative)?;
            let yaml = file.current().context("catalog changed while reading")?;
            let mut item = Definition::parse(kind, &id, yaml)
                .with_context(|| Error::invalid_argument(format!("invalid {relative}")))?;
            if let Definition::Task(task) = &mut item {
                // A pending edit or deletion must still check consumers of the old ID.
                task.resolve_skills(&crate::embedded::aliases()?, |old| {
                    Ok(catalog.origin("skill", old).is_some()
                        || except == Some(path("skill", old)?.as_str()))
                })?;
            }
            catalog.insert(item, Origin::Project);
        }
        Ok(())
    }

    fn verify(&self, catalog: &Catalog) -> Result<()> {
        catalog.validate(Catalog::builtin()?)?;
        let templates = store::docs::templates(self.root, None)?;
        for task in &catalog.tasks {
            for template in task.outputs.values().filter_map(|out| out.template.as_ref()) {
                ensure!(
                    templates["templates"]
                        .as_array()
                        .is_some_and(|all| all.iter().any(|t| t["id"] == *template)),
                    Error::failed_precondition(format!(
                        "missing template {template} required by {}",
                        task.id
                    ))
                );
            }
        }
        Ok(())
    }

    /// All definitions in effect in this checkout.
    ///
    /// # Errors
    /// A file or reference is invalid.
    pub fn catalog(&self) -> Result<Catalog> {
        let catalog = self.overlay(None)?;
        self.verify(&catalog)?;
        Ok(catalog)
    }

    /// Reset a template override or remove an unused project template.
    ///
    /// # Errors
    /// The revision changed, or a task or document still needs this project template.
    pub fn delete_template(&self, id: &str, revision: &str) -> Result<()> {
        store::docs::delete_template(self.root, id, revision, || {
            let catalog = self.overlay(None)?;
            for task in catalog.tasks {
                ensure!(
                    !task.outputs.values().any(|out| out.template.as_deref() == Some(id)),
                    Error::failed_precondition(format!("task {} uses template {id}", task.id))
                );
            }
            Ok(())
        })
    }

    /// Compare a project definition with the installed version.
    ///
    /// # Errors
    /// The ID is missing or malformed.
    pub fn compare(&self, kind: &str, id: &str) -> Result<Value> {
        let catalog = self.catalog()?;
        let current = catalog.inspect(Some(kind), Some(id))?;
        let base = Catalog::builtin()?;
        let origin = catalog.origin(kind, id);
        let builtin = if origin == Some(Origin::Project) {
            None
        } else {
            Some(base.inspect(Some(kind), Some(id))?)
        };
        Ok(json!({"origin":origin,"current":current,"builtin":builtin}))
    }

    /// Publish a complete definition after checking its consumers.
    ///
    /// # Errors
    /// Missing references, invalid contracts or a concurrent edit.
    pub fn save(&self, item: &Definition) -> Result<()> {
        let (kind, id) = item.key();
        let path = path(kind, id)?;
        let _lock = resources::lock(self.root, resources::CATALOG_LOCK)?;
        let file = Resource::open(self.root, &path)?;
        let mut catalog = self.overlay(Some(&path))?;
        catalog.insert(item.clone(), Origin::Project);
        self.verify(&catalog)?;
        let mut value = serde_json::to_value(item)?;
        value.as_object_mut().context("expected a definition")?.remove("id");
        let text = serde_saphyr::to_string(&value)?;
        ensure!(
            serde_json::to_value(Definition::parse(kind, id, &text)?)?
                == serde_json::to_value(item)?,
            Error::invalid_argument("the definition cannot be represented in YAML")
        );
        file.save(&text)
    }

    /// Remove a project file. Built-in definitions always remain available.
    ///
    /// # Errors
    /// Missing project definition or another entry would become invalid.
    pub fn delete(&self, kind: &str, id: &str) -> Result<()> {
        let path = path(kind, id)?;
        let _lock = resources::lock(self.root, resources::CATALOG_LOCK)?;
        let file = Resource::open(self.root, &path)?;
        if file.current().is_none() {
            ensure!(
                Catalog::builtin()?.origin(kind, id).is_none(),
                Error::failed_precondition(format!("built-in {kind} {id} cannot be deleted"))
            );
            return Err(crate::catalog::missing(kind, id).into());
        }
        self.verify(&self.overlay(Some(&path))?)?;
        file.remove()
    }
}
