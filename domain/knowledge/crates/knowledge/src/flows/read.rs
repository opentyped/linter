//! Product flows are browsed independently or from the graph nodes they visit.
use super::process::{Process, ResolvedNode, all};
use crate::{CodeReference, Note, sources::Sources};
use anyhow::{Result, ensure};
use error::Error;
use ontology::{Evidence, flow::Flow};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};
use utoipa::ToSchema;

/// One visit from a flow to a graph entity.
#[derive(Debug, Serialize, ToSchema)]
pub struct FlowLink {
    /// Name of the flow.
    pub flow: String,
    /// Step within the flow.
    pub step: String,
    /// Name of the graph.
    pub graph: String,
    /// Local name of the node.
    pub entity: String,
}

impl FlowLink {
    fn visits<'a>(
        name: &'a str,
        flow: &'a Flow,
        graph: &'a str,
    ) -> impl Iterator<Item = Self> + 'a {
        flow.steps.iter().filter(move |(_, visit)| visit.node.graph == graph).map(
            move |(step, visit)| Self {
                flow: name.to_owned(),
                step: step.clone(),
                graph: graph.to_owned(),
                entity: visit.node.entity.clone(),
            },
        )
    }
}

/// A named process and the graphs it uses.
#[derive(Debug, Serialize, ToSchema)]
pub struct FlowSummary {
    /// Flow name.
    pub name: String,
    /// What this process does.
    pub description: String,
    /// Names of all referenced graphs.
    pub graphs: Vec<String>,
}

impl FlowSummary {
    fn new(name: String, flow: Flow) -> Self {
        let graphs: BTreeSet<_> = flow.steps.into_values().map(|s| s.node.graph).collect();
        Self { name, description: flow.description, graphs: graphs.into_iter().collect() }
    }
}

/// Read the full definition, source and current references for one procedure.
#[derive(Debug, Serialize, ToSchema)]
pub struct FlowView {
    /// Flow name.
    pub name: String,
    /// Digest for the next edit or simulation.
    pub revision: String,
    /// Reviewed document excerpt establishing order and conditions.
    pub source: Evidence,
    /// True if the quoted document changed.
    pub source_stale: bool,
    /// Steps, choices and examples.
    pub definition: Flow,
    /// Concrete node identity keyed by step name.
    pub nodes: BTreeMap<String, ResolvedNode>,
    /// Discussion associated with the steps.
    pub notes: Vec<Note>,
    /// Links to implementations of the individual steps.
    pub references: Vec<CodeReference>,
}

impl FlowView {
    fn read(root: &Path, name: String) -> Result<Self> {
        let (flow, revision) = Process::read(root, &name)?;
        let nodes = flow.validate(root, &name)?;
        let source_stale = !Sources::new(root).current(&flow.source)?;
        let references = CodeReference::inspect(root, flow.references)?;
        Ok(Self {
            name,
            revision,
            nodes,
            source_stale,
            references,
            notes: flow.notes,
            source: flow.source,
            definition: flow.definition,
        })
    }
}

/// Available flows with an optional selection.
#[derive(Debug, Serialize, ToSchema)]
pub struct FlowLibrary {
    /// Matching processes.
    pub flows: Vec<FlowSummary>,
    /// Complete selection, when requested.
    pub current: Option<FlowView>,
}

/// List independent flows, inspect one, or trace uses of a graph or node.
#[derive(Deserialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub struct FlowQuery {
    /// Inspect this flow by name.
    pub name: Option<String>,
    /// List flows that use any node in this graph.
    pub graph: Option<String>,
    /// Narrow the graph filter to one entity.
    pub entity: Option<String>,
}

impl FlowQuery {
    fn validate(&self) -> Result<()> {
        ensure!(
            self.entity.is_none() || self.graph.is_some(),
            Error::invalid_argument("specify the graph for the selected entity")
        );
        ensure!(
            self.name.is_none() || self.graph.is_none(),
            Error::invalid_argument("select a flow or filter by graph")
        );
        Ok(())
    }

    /// Load the selection and short descriptions for navigation.
    ///
    /// # Errors
    /// Invalid filter, missing flow, invalid node reference or unreadable project file.
    pub fn read(self, root: &Path) -> Result<FlowLibrary> {
        self.validate()?;
        let current = self.name.map(|name| FlowView::read(root, name)).transpose()?;
        let mut flows = Vec::new();
        for entry in all(root)? {
            let (name, process) = entry?;
            if self
                .graph
                .as_deref()
                .is_none_or(|graph| process.visits(graph, self.entity.as_deref()))
            {
                flows.push(FlowSummary::new(name, process.definition));
            }
        }
        Ok(FlowLibrary { flows, current })
    }
}

pub(crate) fn list_all(
    root: &Path,
    graph: Option<&str>,
) -> Result<(Vec<FlowSummary>, Vec<FlowLink>)> {
    let mut flows = Vec::new();
    let mut links = Vec::new();
    for entry in all(root)? {
        let (name, process) = entry?;
        if let Some(graph) = graph {
            links.extend(FlowLink::visits(&name, &process.definition, graph));
        }
        flows.push(FlowSummary::new(name, process.definition));
    }
    Ok((flows, links))
}
