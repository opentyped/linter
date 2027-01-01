//! Read the release's definitions and trusted execution settings together.
//! An ID comes from the file path. Project overrides supply editable content only.
use anyhow::{Context as _, Result, ensure};
use include_dir::{Dir, File, include_dir};
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;

static SOURCE: Dir = include_dir!("$CARGO_MANIFEST_DIR/../../workflow");

/// Operations the runner handles itself. Ordinary tasks need no execution metadata.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Role {
    Brief,
    Independent,
    Interview,
    Consent,
    DraftGoal,
    SaveGoal,
    ProposePolicy,
    ApplyPolicy,
    LeadReview,
    Report,
    Inventory,
    Ledger,
    Notes,
    Extraction,
    Compliance,
    Ontology,
    Assess,
    Verify,
    Edit,
    Baseline,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "snake_case")]
pub(crate) enum SetupKind {
    Empty,
    Existing,
}

/// How a project override may extend the embedded workflow.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Sequence {
    #[default]
    Free,
    Reference,
    Design,
    Ordered,
    Baseline,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct Constraints {
    pub sequence: Sequence,
    pub setup: Option<SetupKind>,
    pub review_through: Option<String>,
    pub all_read_only: bool,
    pub annotation_layers: Vec<String>,
    pub package_evidence: bool,
    pub allow_unchanged_policy: bool,
}

#[derive(Default)]
pub(crate) struct Execution {
    ordinary: Constraints,
    workflows: BTreeMap<String, Constraints>,
    tasks: BTreeMap<Role, Vec<String>>,
    pub aliases: BTreeMap<String, String>,
}

impl Execution {
    pub(crate) fn policy(&self, workflow: &str) -> &Constraints {
        self.workflows.get(workflow).unwrap_or(&self.ordinary)
    }

    pub(crate) fn review_modes(&self) -> Vec<String> {
        self.workflows
            .iter()
            .filter(|(_, r)| r.review_through.is_some())
            .map(|(id, _)| id.clone())
            .collect()
    }

    pub(crate) fn setup(&self, kind: SetupKind) -> Result<&str> {
        self.workflows
            .iter()
            .find(|(_, p)| p.setup == Some(kind))
            .map(|(id, _)| id.as_str())
            .with_context(|| format!("no setup workflow for {kind:?}"))
    }

    pub(crate) fn tasks(&self, role: Role) -> &[String] {
        self.tasks.get(&role).map_or(&[], Vec::as_slice)
    }

    pub(crate) fn has(&self, role: Role, id: &str) -> bool {
        self.tasks(role).iter().any(|t| t == id)
    }

    pub(crate) fn task(&self, role: Role) -> Result<&str> {
        let [id] = self.tasks(role) else {
            anyhow::bail!("expected exactly one embedded task for {role:?}");
        };
        Ok(id)
    }

    fn workflow(&mut self, id: &str, policy: Constraints) -> Result<()> {
        if let Some(kind) = policy.setup {
            ensure!(self.setup(kind).is_err(), "duplicate {kind:?} setup in {id}");
        }
        self.workflows.insert(id.into(), policy);
        Ok(())
    }

    fn register(&mut self, kind: &str, id: &str, config: Value) -> Result<()> {
        match kind {
            "workflow" => self.workflow(id, serde_json::from_value(config)?),
            "task" => {
                for role in Vec::<Role>::deserialize(config)? {
                    let tasks = self.tasks.entry(role).or_default();
                    role.check(id, tasks)?;
                    tasks.push(id.into());
                }
                Ok(())
            }
            _ => anyhow::bail!("invalid execution setting for {kind} {id}"),
        }
    }
}

impl Role {
    fn check(self, id: &str, tasks: &[String]) -> Result<()> {
        let shared = matches!(self, Self::Assess | Self::Verify | Self::Edit | Self::Baseline);
        ensure!(shared || tasks.is_empty(), "multiple tasks for {self:?}, including {id}");
        ensure!(!tasks.iter().any(|t| t == id), "duplicate {self:?} in {id}");
        Ok(())
    }
}

struct BundledEntry<'a> {
    path: &'a str,
    name: &'a str,
    data: Value,
}

impl<'a> BundledEntry<'a> {
    fn read(file: &'a File<'_>) -> Result<Option<Self>> {
        let path = file.path().to_str().context("invalid bundled path")?;
        let Some(name) = path.strip_suffix(".yml") else { return Ok(None) };
        let text = file.contents_utf8().context("invalid bundled text")?;
        let data =
            serde_saphyr::from_str(text).with_context(|| format!("invalid bundled YAML {path}"))?;
        Ok(Some(Self { path, name, data }))
    }

    fn register(
        mut self,
        rules: &mut Execution,
        insert: &mut impl FnMut(&str, &str, Value) -> Result<()>,
    ) -> Result<()> {
        if self.name == "aliases" {
            rules.aliases = serde_json::from_value(self.data)?;
            return Ok(());
        }
        let (folder, id) = self.name.split_once('/').context("missing catalog folder")?;
        let kind = folder.strip_suffix('s').context("unknown catalog folder")?;
        if let Some(config) = self.data.as_object_mut().and_then(|map| map.remove("execution")) {
            rules.register(kind, id, config)?;
        }
        insert(kind, id, self.data)
    }
}

impl Execution {
    /// Roles are trusted only on entries shipped in this binary.
    pub(super) fn load(mut insert: impl FnMut(&str, &str, Value) -> Result<()>) -> Result<Self> {
        let mut rules = Self::default();
        let mut folders = vec![&SOURCE];
        while let Some(dir) = folders.pop() {
            folders.extend(dir.dirs());
            for file in dir.files() {
                let Some(entry) = BundledEntry::read(file)? else { continue };
                let path = entry.path;
                entry
                    .register(&mut rules, &mut insert)
                    .with_context(|| format!("invalid bundled entry {path}"))?;
            }
        }
        Ok(rules)
    }
}
