//! Discovery and dispatch share the same allowlist. Recheck the live task at each lookup.
use crate::{Tool, input::PROPERTIES};
use serde_json::{Map, Value, json};
use workflow::Question;

const BRIEF: &str = "workflow_brief";
const INPUTS: &str = "workflow_inputs";
const SUBMIT: &str = "workflow_submit";
const CONSOLIDATE: &str = "workflow_consolidate";
const DIFF: &str = "workflow_diff";
const ASSIGNMENT: &str = Question::ASSIGNMENT;

#[derive(Clone, Copy)]
pub(super) struct Access {
    pub(super) coordinator: bool,
    pub(super) checkout: bool,
    pub(super) writable: bool,
}

const READS: &[&str] = &[
    "code_search",
    "code_outline",
    "code_expand",
    "code_impact",
    "arch_overview",
    "arch_dependencies",
    "arch_rules",
    "arch_check",
    "knowledge_read",
    "knowledge_graphs",
    "ontology_read",
    "knowledge_notes",
    "knowledge_senses",
    "knowledge_evaluate",
    "flows_read",
    "flows_run",
    "docs_read",
    "docs_templates_read",
    "docs_search",
    "annotations_read",
    "annotations_search",
    "catalog_search",
    "catalog_read",
];
const WRITES: &[&str] = &[
    "ontology_save",
    "knowledge_save",
    "knowledge_manage",
    "knowledge_note",
    "knowledge_link",
    "flows_save",
    "docs_save",
    "docs_append",
    "docs_templates_create",
    "docs_templates_edit",
    "docs_templates_delete",
    "annotations_save",
    "annotations_delete",
    "catalog_save",
    "catalog_delete",
];

impl Access {
    pub(super) fn allows(self, name: &str) -> bool {
        match name {
            BRIEF | INPUTS | SUBMIT | "workflow_output" => true,
            CONSOLIDATE | DIFF => self.coordinator,
            _ => {
                self.checkout && (READS.contains(&name) || self.writable && WRITES.contains(&name))
            }
        }
    }
}

pub(super) fn bind(name: &str, id: &str, arguments: &mut Map<String, Value>) {
    if matches!(name, BRIEF | INPUTS | SUBMIT | CONSOLIDATE) {
        arguments.entry(ASSIGNMENT).or_insert_with(|| json!(id));
    }
}

pub(super) fn describe(mut tool: Tool, id: &str) -> Tool {
    let name = tool.name.as_str();
    if matches!(name, BRIEF | INPUTS | SUBMIT | CONSOLIDATE) {
        tool.takes[PROPERTIES][ASSIGNMENT] = json!({"type":"string","const":id,"default":id});
        if let Some(fields) = tool.takes.get_mut("required").and_then(Value::as_array_mut) {
            fields.retain(|field| field != ASSIGNMENT);
        }
    } else if name == DIFF {
        tool.description = "Inspect one group from the current brief's groups map.".into();
        group_diff(&mut tool.takes);
    }
    tool
}

fn group_diff(schema: &mut Map<String, Value>) {
    if let Some(fields) = schema[PROPERTIES].as_object_mut() {
        fields.remove("stage");
        fields.insert(ASSIGNMENT.into(), json!({"type":"string"}));
    }
    schema.insert("required".into(), json!(["run", ASSIGNMENT]));
}
