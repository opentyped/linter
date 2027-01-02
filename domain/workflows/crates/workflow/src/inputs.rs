//! Visibility and integrity of the inputs for a single task.
use crate::{
    Artifact, Assignment, Context, Kind, Run, StageState, run::Frozen, stage::ReviewPolicy,
};
use anyhow::{Context as _, Result};
use error::Error;
use hash::Sha256;
use serde_json::{Value, json};
use std::{collections::BTreeMap, path::Path};

/// Resolve references in workflow order before sorting by name for display and approval.
#[derive(Default)]
pub(crate) struct Inputs {
    pub artifacts: BTreeMap<String, Artifact>,
    brief: Option<String>,
    pub(super) earlier: bool,
}

impl Inputs {
    pub(super) fn request(
        &self,
        root: &Path,
        run: &Run,
        stage: &StageState,
        item: &Assignment,
    ) -> Result<String> {
        if item.mandate.context != Context::Blind || stage.position == 1 {
            return Ok(run.header.request.clone());
        }
        self.sanitized(root)
    }

    fn sanitized(&self, root: &Path) -> Result<String> {
        let key = self.brief.as_ref().context(Error::failed_precondition(
            "blind design needs a published requirements brief",
        ))?;
        let brief = &self.artifacts[key];
        if brief.size > 2_048 {
            return Ok(format!("Read the sanitized brief by output ID {}.", brief.id));
        }
        Ok(match brief.read_json(root)? {
            Value::String(text) => text,
            previous => previous.to_string(),
        })
    }

    pub(crate) fn digest(&self, run: &Run, stage: &StageState, item: &Assignment) -> String {
        let material = json!([run.header.id, stage.baseline, item.id, self.artifacts]);
        Sha256::of(material.to_string().as_bytes()).to_string()
    }

    pub(crate) fn collect(
        run: &Run,
        frozen: &Frozen,
        current: &StageState,
        item: &Assignment,
    ) -> Result<Self> {
        let mut inputs = Self::available(run, frozen, current, item)?;
        // Old consent digests include the full set of published inputs.
        if matches!(frozen.review, ReviewPolicy::EveryStage)
            && item.tasks.iter().any(|task| task.approval)
        {
            return Ok(inputs);
        }
        inputs.retain(run, current);
        Ok(inputs)
    }

    fn retain(&mut self, run: &Run, current: &StageState) {
        let previous = run.stages[..current.position - 1].iter().rfind(|s| s.status == "complete");
        let available = self.artifacts.len();
        self.artifacts.retain(|name, _| {
            let stage = name.split('.').next();
            stage == Some(&current.name)
                || stage == previous.map(|s| s.name.as_str())
                || self.brief.as_ref() == Some(name)
        });
        self.earlier = self.artifacts.len() != available;
    }

    // Both discovery and reads use the same publication, selection and blind-design filters.
    pub(crate) fn available(
        run: &Run,
        frozen: &Frozen,
        current: &StageState,
        item: &Assignment,
    ) -> Result<Self> {
        // Consent never contributes to its own proposal.
        let consent = item.tasks.iter().any(|t| t.approval);
        let last = current.position - usize::from(consent);
        let mut inputs = Self::default();
        for stage in run.stages.iter().take(last) {
            for group in stage.visible_to(item) {
                let publish = if stage.position == current.position || group.coordinator() {
                    None
                } else {
                    group.definition(stage, frozen)?.publish.as_deref()
                };
                let blind = item.mandate.context == Context::Blind && group.id != item.id;
                inputs.append(&stage.name, group, blind, publish)?;
            }
        }
        Ok(inputs)
    }

    pub(crate) fn lookup(&self, query: Option<&str>, offset: usize) -> Value {
        const PAGE: usize = 12;
        let search = query.unwrap_or_default().trim().to_lowercase();
        let mut matches: Vec<_> =
            self.artifacts.iter().filter(|(name, _)| name.contains(&search)).collect();
        matches.sort_by_key(|(_, artifact)| std::cmp::Reverse(artifact.id));
        let next = offset.saturating_add(PAGE);
        let page: Vec<_> = matches.iter().skip(offset).take(PAGE)
            .map(|(name, artifact)| json!({"name": name, "id": artifact.id, "kind": artifact.kind, "size":artifact.size}))
            .collect();
        json!({"inputs":page, "next": (next < matches.len()).then_some(next)})
    }

    fn append(
        &mut self,
        stage: &str,
        group: &Assignment,
        blind: bool,
        allowed: Option<&[String]>,
    ) -> Result<()> {
        let defaults = crate::Library::released()?;
        let accepted = group.tasks.iter().filter_map(|task| Some((task, task.accepted()?)));
        for (task, result) in accepted {
            for artifact in &result.outputs {
                let reference = format!("{}.{}", task.alias, artifact.name);
                let published = allowed.is_none_or(|names| names.contains(&reference));
                let brief =
                    artifact.name == "brief" && defaults.declares(&task.task, "brief", Kind::Text);
                if published && (!blind || brief) {
                    let key = format!("{stage}.{}.{reference}", group.name);
                    self.include(key, artifact, blind);
                }
            }
        }
        Ok(())
    }

    fn include(&mut self, key: String, artifact: &Artifact, blind: bool) {
        // A blind reader sees only the latest published requirements brief.
        if blind && let Some(old) = self.brief.replace(key.clone()) {
            self.artifacts.remove(&old);
        }
        self.artifacts.insert(key, artifact.clone());
    }
}
