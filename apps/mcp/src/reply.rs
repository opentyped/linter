//! Format one tool result for the reader. Execution and permissions belong to the registry.
mod annotations;
mod architecture;
mod catalog;
mod code;
mod discussion;
mod documents;
mod flow;
mod graph;
mod ontology;
mod text;
mod workflow;

use self::{
    annotations::Annotations,
    architecture::Report,
    catalog::Catalog,
    code::Code,
    documents::Documents,
    flow::Flow,
    graph::Graph,
    ontology::Ontology,
    text::{ANNOTATIONS, ASSIGNMENT, Text},
    workflow::Workflow,
};
use error::Error;
use serde_json::{Map, Value};
use toolbox::Toolbox;

/// Presentation options stay with the MCP renderer. All transports share the same query.
fn details(tool: &str) -> Option<&'static str> {
    match tool {
        "code_expand" => {
            Some("Include nearby declarations and name-only matches. Ignored when context is set.")
        }
        "arch_overview" => {
            Some("Show the full layer tree and gaps, or include project-wide rules with a path.")
        }
        "workflow_status" => Some("Show the full request and every stage with its status."),
        _ => None,
    }
}

pub(super) fn options(tool: &str, schema: &mut Map<String, Value>) {
    if let Some(description) = details(tool) {
        schema[text::PROPERTIES]["details"] = serde_json::json!({
            "type": "boolean", "default": false, (text::DESCRIPTION): description
        });
    }
}

/// Retain only what cannot be inferred from the result.
pub(super) struct Request<'a> {
    tool: &'a str,
    subject: String,
    offset: u64,
    delete: bool,
    overview: bool,
    details: bool,
}

impl<'a> Request<'a> {
    fn new(tool: &'a str, args: &mut Map<String, Value>) -> error::Result<Self> {
        let details = match details(tool).and_then(|_| args.remove("details")) {
            Some(Value::Bool(value)) => value,
            Some(_) => return Err(Error::invalid_argument("expected boolean").at("details")),
            None => false,
        };
        let key = match tool {
            "code_search" => "query",
            "arch_overview" | "arch_dependencies" => "path",
            name if name.starts_with("workflow_") => ASSIGNMENT,
            "flows_save" | "flows_run" => "name",
            "knowledge_save" | "knowledge_link" | "knowledge_note" => "graph",
            "ontology_save" => "ontology",
            _ => "id",
        };
        let subject = args
            .get(key)
            .or_else(|| args.get("flow"))
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let delete = args.get("delete").is_some_and(|v| v == true);
        let offset = args.get("offset").and_then(Value::as_u64).unwrap_or_default();
        let overview = args.get("overview").and_then(Value::as_bool).unwrap_or_default();
        Ok(Self { tool, subject, offset, delete, overview, details })
    }

    pub(super) fn execute(
        tools: &Toolbox,
        name: &'a str,
        mut args: Map<String, Value>,
    ) -> error::Result<String> {
        if matches!(name, "workflow_output" | "workflow_diff") {
            args.entry("limit").or_insert_with(|| Value::from(4096));
        }
        let request = Self::new(name, &mut args)?;
        let result = tools.call(name, args)?;
        Ok(request.render(&result))
    }

    fn render(&self, answer: &Value) -> String {
        let mut text = Text::default();
        let out = &mut text;
        let (family, action) = self.tool.split_once('_').unwrap_or_default();
        match family {
            "arch" => Report { out, details: self.details }.show(
                action,
                answer.as_str().unwrap_or_default(),
                self.subject.is_empty(),
            ),
            "code" => {
                return Code::new(self.offset, self.details).show(action, answer, &self.subject);
            }
            "catalog" => Catalog { out }.show(action, answer, &self.subject),
            "docs" => Documents { out }.show(action, answer),
            ANNOTATIONS => Annotations { out }.show(action, answer),
            "workflow" => Workflow { out, details: self.details }.show(
                action,
                answer,
                &self.subject,
                self.offset,
            ),
            "knowledge" => Graph { out, overview_offset: self.overview.then_some(self.offset) }
                .show(action, answer, &self.subject, self.delete),
            "flows" => Flow { out }.show(action, answer, &self.subject, self.delete),
            "ontology" => Ontology { out }.show(action, answer, &self.subject, self.delete),
            _ => out.value(answer),
        }
        text.next(answer);
        text.finish()
    }
}

/// A tool failure safe to send back to an agent.
#[must_use]
pub(super) fn diagnostic(error: &Error) -> String {
    Failure(error).message()
}

/// Render only public diagnostics. The cause chain stays private.
struct Failure<'a>(pub(super) &'a Error);

impl Failure<'_> {
    fn message(&self) -> String {
        let error = self.0;
        let mut text = Text::default();
        self.describe(&mut text);
        for (name, value) in &error.details.metadata {
            if !error.message.contains(value) {
                text.field(name, value);
            }
        }
        text.finish()
    }

    fn label(&self) -> String {
        let mut kind = self.0.kind.as_str().replace('_', " ");
        kind[..1].make_ascii_uppercase();
        match &self.0.reason {
            Some(reason) => format!("{kind} ({reason})"),
            None => kind,
        }
    }

    fn describe(&self, out: &mut Text) {
        let error = self.0;
        let label = self.label();
        if let [field] = error.details.fields.as_slice()
            && (field.message == error.message || error.message.starts_with("invalid field "))
        {
            out.line(format!("{label} — {}: {}", field.field, field.message));
            return;
        }
        out.line(format!("{label} — {}", error.message));
        self.fields(out);
    }

    fn fields(&self, out: &mut Text) {
        let message = &self.0.message;
        for field in &self.0.details.fields {
            if field.field == "graph" && field.message == "required" {
                out.line("Use `knowledge_graphs` to list available graph names.");
            } else if !message.contains(&field.message) || !message.contains(&field.field) {
                out.field(&field.field, &field.message);
            }
        }
    }
}
