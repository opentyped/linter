//! Resolve the nodes visited by one persisted process.
use crate::{
    Note, Receipt,
    files::{self, FLOWS, revision, yaml},
    invalid,
    link::{Link, Owner},
    project::{Design, check_targets},
    sources::Sources,
};
use anyhow::{Context as _, Result, ensure};
use error::Error;
use ontology::{Evidence, Graph, flow::Flow};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, btree_map::Entry},
    path::Path,
};
use store::resources::{self, Resource};
use utoipa::ToSchema;
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Process {
    pub(crate) source: Evidence,
    pub(crate) definition: Flow,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) notes: Vec<Note>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub(crate) references: BTreeMap<String, Link>,
}

/// Single concrete target used to navigate from a flow to a graph.
#[derive(Debug, Serialize, ToSchema)]
#[schema(as=FlowNodeInfo)]
pub struct ResolvedNode {
    /// Concrete noun ID in the step's graph.
    pub id: String,
    /// Entity type from the referenced graph.
    pub kind: String,
}

impl Process {
    pub(crate) fn parse(name: &str, text: Option<&str>) -> Result<Self> {
        let body = text.with_context(|| Error::not_found(format!("unknown flow {name}")))?;
        serde_saphyr::from_str(body)
            .with_context(|| format!("invalid flow {name}"))
            .map_err(invalid)
            .map_err(Into::into)
    }

    pub(crate) fn read(root: &Path, name: &str) -> Result<(Self, String)> {
        let file = files::resource(root, FLOWS, name)?;
        Ok((Self::parse(name, file.current())?, revision(file.current())))
    }

    pub(super) fn visits(&self, graph: &str, entity: Option<&str>) -> bool {
        self.definition
            .steps
            .values()
            .any(|s| s.node.graph == graph && entity.is_none_or(|name| name == s.node.entity))
    }

    pub(super) fn resolve(&self, name: &str, step: &str, graph: &Graph) -> Result<ResolvedNode> {
        let node = &self.definition.steps[step].node;
        let entity=graph.entities.get(&node.entity).with_context(||Error::invalid_argument(format!(
            "Flow {name}, step {step} needs node {} in graph {}. Update this step before removing the node.",node.entity,node.graph)))?;
        Ok(ResolvedNode { id: entity.concept(&node.entity), kind: entity.kind.clone() })
    }

    pub(crate) fn validate(
        &self,
        root: &Path,
        name: &str,
    ) -> Result<BTreeMap<String, ResolvedNode>> {
        self.definition.validate().map_err(invalid)?;
        check_targets(Owner::Flow(name, &self.definition), &self.notes, &self.references)?;
        let mut graphs = BTreeMap::new();
        let mut nodes = BTreeMap::new();
        for (step, visit) in &self.definition.steps {
            let graph = match graphs.entry(&visit.node.graph) {
                Entry::Occupied(entry) => entry.into_mut(),
                Entry::Vacant(slot) => {
                    let (design, _) = Design::read(root, &visit.node.graph, None)?;
                    design.validate(root)?;
                    slot.insert(design.graph)
                }
            };
            nodes.insert(step.clone(), self.resolve(name, step, graph)?);
        }
        Ok(nodes)
    }

    pub(crate) fn ready(&self, root: &Path, name: &str) -> Result<()> {
        self.validate(root, name)?;
        ensure!(
            Sources::new(root).current(&self.source)?,
            Error::failed_precondition(format!(
                "Review the citation in {} for flow {name} before simulation",
                self.source.document
            ))
        );
        Ok(())
    }

    pub(crate) fn save(
        &self,
        root: &Path,
        name: &str,
        file: Resource<'_>,
        mut receipt: Receipt,
    ) -> Result<Receipt> {
        self.validate(root, name)?;
        let body = yaml(self)?;
        receipt.revision = revision(Some(&body));
        file.save(&body)?;
        Ok(receipt)
    }
}

pub(super) fn all(root: &Path) -> Result<impl Iterator<Item = Result<(String, Process)>> + '_> {
    let names = resources::names(root, FLOWS, ".yaml", false)?;
    Ok(names.into_iter().map(|name| {
        files::validate(&name)?;
        let file = Resource::open(root, format!("{FLOWS}/{name}.yaml"))?;
        let process = Process::parse(&name, file.current())?;
        Ok((name, process))
    }))
}
