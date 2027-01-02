//! Summaries lead with the relationships. Detailed reads preserve evidence and edit handles.
use super::{
    discussion::Discussion,
    ontology::Ontology,
    text::{ASSERTIONS, Fields, PROPERTIES, REFERENCES, Text},
};
use serde_json::Value;
use std::collections::BTreeSet;

const PROPERTY_BYTES: usize = 160;

pub(super) struct Graph<'a> {
    pub(super) out: &'a mut Text,
    pub(super) overview_offset: Option<u64>,
}

impl Graph<'_> {
    pub(super) fn show(&mut self, action: &str, answer: &Value, name: &str, delete: bool) {
        match action {
            "graphs" => self.graphs(answer),
            "read" => self.graph(answer),
            "senses" => Ontology { out: self.out }.senses(answer),
            "notes" => Discussion { out: self.out }.read(answer),
            "evaluate" => self.evaluation(answer),
            "note" => {
                let verb = if delete { "Removed" } else { "Saved" };
                self.out.line(format!("{verb} note {} on {name}", answer.word("note_id")));
                self.out.revision(answer);
            }
            "save" | "manage" | "link" => self.saved(answer, name),
            _ => self.out.value(answer),
        }
    }

    fn graphs(&mut self, answer: &Value) {
        if answer["graphs"].rows().is_empty() {
            self.out.line("No graphs in this project.");
        }
        for graph in answer["graphs"].rows() {
            self.header(graph.word("name"), graph);
        }
    }

    fn graph(&mut self, graph: &Value) {
        let summary = graph["statements"].is_object();
        self.header(graph.word("graph_name"), graph);
        self.claims(graph, summary);
        self.out.section("Pending decisions", &graph["pending"]);
        self.out.field("Stale citations", &graph["stale"].plain());
        self.out.section("Questions", &graph["questions"]);
        if graph["entities"].present() {
            self.entities(graph, summary);
        }
        if !summary {
            self.details(graph);
        }
    }

    fn header(&mut self, name: &str, graph: &Value) {
        self.out.line(format!("Graph: {name} · Ontology: {}", graph.word("ontology")));
        self.out.line(graph.word("purpose"));
        let Some(counts) = graph.get("counts") else {
            self.out.field("Versions", &graph["versions"].plain());
            return;
        };
        self.out.line(format!(
            "{} entities · {} relationships",
            counts["entities"], counts[ASSERTIONS]
        ));
        self.out.field("Version", graph.word("version"));
        if graph["matches"] != counts[ASSERTIONS] {
            self.out.field("Matching relationships", &graph["matches"].plain());
        }
        if !graph["statements"].is_object() {
            self.out.revision(graph);
        }
    }

    fn claims(&mut self, graph: &Value, summary: bool) {
        let claims = if summary { &graph["statements"] } else { &graph[ASSERTIONS] };
        let mut seen = BTreeSet::new();
        let overview = graph["overview"].rows().iter().filter_map(Value::as_str);
        let all = claims.entries().map(|(id, _)| id);
        for id in overview.chain(all).filter(|id| seen.insert(*id)) {
            if let Some(claim) = claims.get(id) {
                self.claim(id, claim, summary);
            }
        }
    }

    fn entities(&mut self, graph: &Value, summary: bool) {
        self.out.heading("Entities");
        let compact = summary || self.overview_offset.is_some();
        let mut example = None;
        for (name, entity) in graph["entities"].entries() {
            self.out.line(format!("{name} ({})", entity.word("type")));
            if !summary {
                self.out.field("  ID", entity.word("concept"));
            }
            for (key, value) in entity[PROPERTIES].entries() {
                let mut text = value.plain();
                if compact && text.len() > PROPERTY_BYTES {
                    example.get_or_insert(name);
                    text = property_preview(value, &text);
                }
                self.out.field(&format!("  {key}"), &text);
            }
        }
        if let Some(name) = example {
            self.out.line(format!(
                "For full properties, use knowledge_read with the entity name (e.g. focus={name:?}) and omit summary and overview."
            ));
        }
    }

    fn details(&mut self, graph: &Value) {
        if graph["depth"] != graph["max_depth"] {
            self.out.line(format!(
                "Grouped at depth {} of {}. Depth 0 groups nouns and verbs separately. Higher depths show more specific meanings.",
                graph["depth"], graph["max_depth"]
            ));
            for edge in graph["edges"].rows() {
                self.out.line(format!("{} · {} total", edge["labels"].plain(), edge["total"]));
            }
        }
        Ontology { out: self.out }.concepts(graph);
        self.usages(graph);
        Discussion { out: self.out }.links(graph);
        Containers { graph, overview: self.overview_offset == Some(0) }.show(self.out);
    }

    fn usages(&mut self, graph: &Value) {
        for usage in graph["uses"].rows() {
            self.out.line(format!(
                "{} used by {} / {}",
                usage.word("entity"),
                usage.word("flow"),
                usage.word("step")
            ));
        }
    }

    fn claim(&mut self, id: &str, claim: &Value, summary: bool) {
        self.out.line(Statement(claim).describe());
        if summary {
            self.out.field("  Sources", &claim["documents"].plain());
        } else {
            self.out.field("  ID", id);
            self.out.field("  Proposal", claim.word("proposal"));
            self.out.field("  Prerequisites", &claim["prerequisites"].plain());
            Discussion { out: self.out }.rule(claim);
        }
    }

    fn evaluation(&mut self, answer: &Value) {
        if answer["results"].rows().is_empty() {
            self.out.line(format!(
                "Graph {} has no sourced policy rules to test against this scenario.",
                answer.word("graph_name")
            ));
        }
        for result in answer["results"].rows() {
            self.out.line(format!(
                "{} · {} · {}",
                result.word("state"),
                Statement(&result["scope"]).triple(),
                result.word("id")
            ));
            Discussion { out: self.out }.rule(result);
        }
    }

    fn saved(&mut self, answer: &Value, name: &str) {
        let name = answer["graph"].as_str().unwrap_or(name);
        self.out.line(format!("Updated {name}"));
        self.out.field("Version", answer.word("version"));
        self.out.revision(answer);
        self.out.field("Pending decisions", &answer["pending"].plain());
        self.out.field("Assertion IDs", &answer[ASSERTIONS].plain());
        self.saved_links(&answer[REFERENCES]);
    }

    fn saved_links(&mut self, links: &Value) {
        if links.rows().len() > 5 {
            self.out.line(format!(
                "{} links saved. Read the graph or flow for link IDs.",
                links.rows().len()
            ));
        } else {
            self.out.field("Link IDs", &links.plain());
        }
    }
}

fn property_preview(value: &Value, text: &str) -> String {
    match value {
        Value::Array(items) => format!("{} items", items.len()),
        _ => format!("{}…", &text[..text.floor_char_boundary(PROPERTY_BYTES)]),
    }
}

struct Statement<'a>(&'a Value);

impl Statement<'_> {
    fn describe(&self) -> String {
        let mut line = Statement(&self.0["triple"]).triple();
        for (show, label) in [
            (self.0["origin"] == "proposed", "proposed"),
            (self.0["origin"] == "pending", "pending"),
            (self.0["disputed"] == true, "disputed"),
            (self.0["has_rule"] == true, "policy rule"),
        ] {
            if show {
                line.push_str(" · ");
                line.push_str(label);
            }
        }
        line
    }

    fn triple(&self) -> String {
        let triple = self.0;
        let mut parts = vec![triple.arrow(["subject", "predicate", "object"])];
        if triple["negative"] == true {
            parts.push("negated".to_owned());
        }
        if triple["mode"] != "descriptive" && triple["mode"].present() {
            parts.push(triple["mode"].plain());
        }
        if triple["roles"].present() {
            parts.push(triple["roles"].plain());
        }
        parts.join(" · ")
    }
}

struct Containers<'a> {
    graph: &'a Value,
    overview: bool,
}

impl Containers<'_> {
    fn show(&self, out: &mut Text) {
        let graph = self.graph;
        let groups = &graph["containers"];
        if !groups.present()
            || self.overview
            || graph["counts"]["entities"].as_u64()
                == Some(graph["entities"].entries().count() as u64)
        {
            out.section("Containers", groups);
            return;
        }
        self.page(out, groups);
    }

    fn page(&self, out: &mut Text, groups: &Value) {
        out.heading("Containers on this page");
        for (name, members) in groups.entries() {
            let visible = members
                .rows()
                .iter()
                .filter_map(Value::as_str)
                .filter(|member| self.graph["entities"].get(*member).is_some())
                .collect::<Vec<_>>();
            out.field(name, &visible.join(", "));
        }
        out.line(
            "Before replacing containers, read the full map with overview=true and summary=false.",
        );
    }
}
