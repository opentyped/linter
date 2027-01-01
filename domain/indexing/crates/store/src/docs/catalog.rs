//! Built-ins are immutable. Each project file supplies a complete replacement.
use super::{
    create::{CreateTemplate, validate_id},
    storage,
    template::{Template, defaults},
};
use crate::resources::{self, Resource};
use anyhow::{Context as _, Result, ensure};
use error::{Error, Kind};
use hash::Sha256;
use serde::{Deserialize, Serialize};
use std::path::Path;

const FOLDER: &str = ".stopslop/templates";
const SUFFIX: &str = ".yml";

/// Where the effective template comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum TemplateOrigin {
    /// Compiled into Stopslop.
    Builtin,
    /// Project replacement of a built-in template.
    Override,
    /// Defined only in this project.
    Project,
}

/// A snapshot for comparison, editing or removal.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct TemplateComparison {
    /// Whether removal is forbidden, restores a built-in or removes a project template.
    pub origin: TemplateOrigin,
    /// Effective definition, including all validation constraints.
    pub current: Template,
    /// The original definition, or null for a project-only template.
    #[schema(required)]
    pub builtin: Option<Template>,
    /// Identifies both the project file and the built-in version reviewed.
    pub revision: String,
}

/// Replace the complete definition reviewed in a template comparison.
#[derive(Deserialize, schemars::JsonSchema, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub struct EditTemplate {
    /// Revision from the last comparison.
    pub revision: String,
    /// Full replacement with the same ID.
    pub template: Template,
}

struct TemplateFile<'a> {
    id: &'a str,
    resource: Resource<'a>,
}

impl<'a> TemplateFile<'a> {
    fn open(root: &'a Path, id: &'a str) -> Result<Self> {
        validate_id(id)?;
        let resource = Resource::open(root, Self::path(id))?;
        Ok(Self { id, resource })
    }

    fn path(id: &str) -> String {
        format!("{FOLDER}/{id}{SUFFIX}")
    }

    fn parse(&self, text: &str) -> Result<Template> {
        let template: Template = serde_saphyr::from_str(text).with_context(|| {
            Error::invalid_argument(format!("invalid template in {}", Self::path(self.id)))
        })?;
        ensure!(
            template.id == self.id,
            Error::invalid_argument(format!("template id does not match {}", Self::path(self.id)))
        );
        template
            .validate_definition()
            .with_context(|| format!("invalid {}", Self::path(self.id)))?;
        Ok(template)
    }
}

/// Add an outline without replacing an existing template.
///
/// # Errors
/// Invalid outline, duplicate id, invalid catalog or storage failure.
pub fn create_template(root: &Path, input: CreateTemplate) -> Result<Template> {
    let template = Template::from_input(input);
    template.validate_definition()?;
    let _lock = storage::lock(root)?;
    let file = TemplateFile::open(root, &template.id)?;
    ensure!(
        file.resource.current().is_none() && Template::builtin(&template.id).is_none(),
        Kind::AlreadyExists.message(format!("template already exists: {}", template.id))
    );
    file.resource.save(&template.encode()?)?;
    Ok(template)
}

/// Return bundled and project templates in display order.
///
/// # Errors
/// Unreadable or invalid project template.
pub fn all_templates(root: &Path) -> Result<Vec<Template>> {
    let mut catalog = Vec::from(defaults());
    for name in resources::names(root, FOLDER, SUFFIX, false)? {
        let file = TemplateFile::open(root, &name)?;
        let Some(text) = file.resource.current() else { continue };
        let template = file.parse(text)?;
        if let Some(entry) = catalog.iter_mut().find(|t| t.id == name) {
            *entry = template;
        } else {
            catalog.push(template);
        }
    }
    Ok(catalog)
}

impl TemplateComparison {
    /// Read the effective definition alongside its built-in version without initializing storage.
    ///
    /// # Errors
    /// Invalid or unknown ID, unreadable or malformed project file.
    pub fn read(root: &Path, id: &str) -> Result<Self> {
        Self::snapshot(&TemplateFile::open(root, id)?)
    }

    fn snapshot(file: &TemplateFile<'_>) -> Result<Self> {
        let id = file.id;
        let builtin = Template::builtin(id);
        if let Some(yaml) = file.resource.current() {
            return Self::project(file.parse(yaml)?, builtin, yaml);
        }
        let current =
            builtin.with_context(|| Error::not_found(format!("unknown template {id}")))?;
        Self::original(current)
    }

    fn original(current: Template) -> Result<Self> {
        let revision = Sha256::of(&serde_json::to_vec(&current)?).to_string();
        Ok(Self {
            origin: TemplateOrigin::Builtin,
            builtin: Some(current.clone()),
            current,
            revision,
        })
    }

    fn project(current: Template, builtin: Option<Template>, text: &str) -> Result<Self> {
        let origin =
            if builtin.is_some() { TemplateOrigin::Override } else { TemplateOrigin::Project };
        let revision = Sha256::of(&serde_json::to_vec(&(&builtin, text))?).to_string();
        Ok(Self { origin, current, builtin, revision })
    }

    fn reviewed(file: &TemplateFile<'_>, revision: &str) -> Result<Self> {
        let snapshot = Self::snapshot(file)?;
        ensure!(
            snapshot.revision == revision,
            Error::aborted(format!("outdated revision for template {}", file.id))
                .with_reason(resources::STALE_REVISION)
        );
        Ok(snapshot)
    }
}

/// Save a complete project replacement for an existing template.
///
/// # Errors
/// Missing template, invalid replacement, changed revision or failed publication.
pub fn edit_template(root: &Path, id: &str, input: EditTemplate) -> Result<TemplateComparison> {
    ensure!(
        input.template.id == id,
        Error::invalid_argument("template id does not match path").at("id")
    );
    input.template.validate_definition()?;
    let _lock = storage::lock(root)?;
    let file = TemplateFile::open(root, id)?;
    let previous = TemplateComparison::reviewed(&file, &input.revision)?;
    let text = input.template.encode()?;
    let result = TemplateComparison::project(input.template, previous.builtin, &text)?;
    file.resource.save(&text)?;
    Ok(result)
}

/// Reset an override or remove an unused project template. For project-only templates,
/// `check_tasks` must reject any task output using this ID. Read the effective task
/// catalog inside the callback, while both document and catalog writers are excluded.
///
/// # Errors
/// Missing, built-in, referenced or changed template, or storage failure.
pub fn delete_template(
    root: &Path,
    id: &str,
    revision: &str,
    check_tasks: impl FnOnce() -> Result<()>,
) -> Result<()> {
    validate_id(id)?;
    let _documents = storage::lock(root)?;
    let file = TemplateFile::open(root, id)?;
    match TemplateComparison::reviewed(&file, revision)?.origin {
        TemplateOrigin::Builtin => {
            Err(Error::failed_precondition(format!("cannot delete built-in template {id}")).into())
        }
        TemplateOrigin::Override => file.resource.remove(),
        TemplateOrigin::Project => file.remove_project(root, check_tasks),
    }
}

impl TemplateFile<'_> {
    fn remove_project(self, root: &Path, check_tasks: impl FnOnce() -> Result<()>) -> Result<()> {
        self.require_unused(root)?;
        let _catalog = resources::lock(root, resources::CATALOG_LOCK)?;
        check_tasks()?;
        self.resource.remove()
    }

    fn require_unused(&self, root: &Path) -> Result<()> {
        for name in storage::ids(root)? {
            let Some(doc) = storage::open(root, &name)?.1 else { continue };
            ensure!(
                doc.header.template != self.id,
                Error::failed_precondition(format!("document {name} uses template {}", self.id))
            );
        }
        Ok(())
    }
}
