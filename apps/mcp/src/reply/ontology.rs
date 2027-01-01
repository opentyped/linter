//! Present a vocabulary in the same direction as its graph relationships.
use super::text::{DEFINITION, DESCRIPTION, Fields, PROPERTIES, Text};
use serde_json::Value;
use std::collections::BTreeSet;

pub(super) struct Ontology<'a> {
    pub(super) out: &'a mut Text,
}

impl Ontology<'_> {
    pub(super) fn show(&mut self, action: &str, answer: &Value, name: &str, delete: bool) {
        if action == "read" {
            self.read(answer);
        } else {
            let verb = if delete { "Removed local" } else { "Saved" };
            self.out.line(format!("{verb} ontology {name}"));
            self.out.revision(answer);
        }
    }

    fn read(&mut self, answer: &Value) {
        if let Some(all) = answer.get("ontologies") {
            for (name, entry) in all.entries() {
                self.out.line(format!("{name} — {}", entry.word(DESCRIPTION)));
                self.out.field("  Types", &entry["types"].plain());
            }
            return;
        }
        let definition = &answer[DEFINITION];
        self.out.line(format!("{} — {}", answer.word("ontology"), definition.word(DESCRIPTION)));
        self.out.revision(answer);
        self.out.line(definition.word("construction"));
        self.out.field("Graphs", &answer["graphs"].plain());
        self.out.field("Flows", &answer["flows"].plain());
        self.types(definition);
        self.relations(definition);
        self.out.section("Display", &definition["display"]);
    }

    fn types(&mut self, definition: &Value) {
        self.out.heading("Types");
        for (name, kind) in definition["types"].entries() {
            self.out.line(format!("{name} — {}", kind.word(DESCRIPTION)));
            self.out.field("  Sense", kind.word("sense"));
            self.properties(&kind[PROPERTIES]);
        }
    }

    fn relations(&mut self, definition: &Value) {
        self.out.heading("Relations");
        for relation in definition["relations"].rows() {
            self.out.line(relation.arrow(["from", "verb", "to"]));
            for (k, v) in relation.entries() {
                if !matches!(k, "from" | "verb" | "to" | "roles") {
                    self.out.field(&format!("  {k}"), &v.plain());
                }
            }
            self.properties(&relation["roles"]);
        }
    }

    fn properties(&mut self, props: &Value) {
        for (name, prop) in props.entries() {
            let mut fields = vec![prop.word("kind").to_owned()];
            if prop["required"] == true {
                fields.push("required".to_owned());
            }
            Self::details(prop, &mut fields);
            self.out.field(&format!("  {name}"), &fields.join(" · "));
        }
    }

    fn details(prop: &Value, fields: &mut Vec<String>) {
        for (key, value) in prop.entries() {
            if !matches!(key, DESCRIPTION | "kind" | "required") {
                fields.push(format!("{key}={}", value.plain()));
            }
        }
        if prop[DESCRIPTION].present() {
            fields.push(prop[DESCRIPTION].plain());
        }
    }

    pub(super) fn senses(&mut self, result: &Value) {
        for term in result["terms"].rows() {
            self.term(term);
        }
        if let Some(parents) = result.get("shared_parents") {
            self.parents(parents);
        }
        self.out.line(result.word("vocabulary"));
        self.out.line(result.word("license"));
    }

    fn term(&mut self, term: &Value) {
        let pos = if term["pos"] == "n" { "noun" } else { "verb" };
        self.out.line(format!("{} ({pos})", term.word("name")));
        self.out.field("Broader match", term.word("broader"));
        if term["candidates"].rows().is_empty() {
            self.out.line("No matching sense.");
        }
        for candidate in term["candidates"].rows() {
            self.out.line(format!(
                "{} · {} — {}",
                candidate.word("id"),
                candidate["words"].plain(),
                candidate.word("gloss")
            ));
            self.paths(candidate);
        }
    }

    fn parents(&mut self, parents: &Value) {
        if parents.rows().is_empty() {
            self.out.line("No shared parents.");
        }
        for parent in parents.rows() {
            let generic = if parent["generic"] == true { " (generic)" } else { "" };
            self.out.line(format!(
                "Shared parent {} · {}{generic} — {}",
                parent.word("id"),
                parent.word("label"),
                parent.word("gloss")
            ));
        }
    }

    pub(super) fn concepts(&mut self, graph: &Value) {
        let shown = graph["entities"]
            .entries()
            .map(|(_, item)| item.word("concept"))
            .collect::<BTreeSet<_>>();
        for (id, term) in graph["concepts"].entries() {
            let name = term.word("name");
            if !shown.contains(id) {
                self.out.line(format!("{name} ({}) · {id}", term.word("pos")));
            }
            self.out.field(&format!("Sense of {name}"), term.word("sense"));
            if term["broader"] == true {
                self.out.line("Broader meaning.");
            }
            self.paths(term);
        }
    }

    fn paths(&mut self, term: &Value) {
        for path in term["paths"].rows() {
            self.out.line(
                path.rows().iter().map(|sense| sense.word("label")).collect::<Vec<_>>().join(" → "),
            );
        }
    }
}
