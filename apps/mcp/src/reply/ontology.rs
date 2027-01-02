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
                self.title(name, entry, entry.word(DESCRIPTION));
                self.out.field("  Types", &entry["types"].plain());
            }
            return;
        }
        let definition = &answer[DEFINITION];
        self.title(answer.word("ontology"), answer, definition.word(DESCRIPTION));
        if answer["revision"] == "new" {
            self.out.line("Use revision=\"new\" to save a local override.");
        } else {
            self.out.revision(answer);
        }
        self.out.line(definition.word("construction"));
        self.out.field("Graphs", &answer["graphs"].plain());
        self.out.field("Flows", &answer["flows"].plain());
        self.types(definition, &answer["type_meanings"]);
        self.relations(definition);
        self.out.section("Display", &definition["display"]);
    }

    fn title(&mut self, name: &str, entry: &Value, description: &str) {
        let origin = match (entry["preset"].as_bool(), entry.word("revision")) {
            (Some(true), "new") => " (built-in)",
            (Some(true), _) => " (local override)",
            _ => "",
        };
        self.out.line(format!("{name}{origin} — {description}"));
    }

    fn types(&mut self, definition: &Value, meanings: &Value) {
        self.out.heading("Types");
        for (name, kind) in definition["types"].entries() {
            self.out.line(format!("{name} — {}", kind.word(DESCRIPTION)));
            if let Some(id) = kind["sense"].as_str() {
                self.out.line(format!("  WordNet sense {id} — {}", meanings[id].word("gloss")));
            }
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
        self.out.line(
            "A sense is one WordNet meaning of a word. If none fits, omit sense to leave the term unresolved.",
        );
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
        self.out.line(term_label(term));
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
                self.out.line(format!("{} · {id}", term_label(term)));
            }
            let sense =
                term["paths"][0].rows().last().map_or_else(|| term.word("sense"), |s| s.word("id"));
            self.out.field(&format!("WordNet sense of {name}"), sense);
            self.out.field("  Meaning", term.word("gloss"));
            self.out.field("Broader match", term.word("broader"));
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

fn term_label(term: &Value) -> String {
    let pos = if term["pos"] == "n" { "noun" } else { "verb" };
    format!("{} ({pos})", term.word("name"))
}
