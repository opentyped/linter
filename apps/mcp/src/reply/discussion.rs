//! Keep discussion, cited evidence and links to code visibly distinct.
use super::text::{ASSERTIONS, Fields, REFERENCES, Text};
use serde_json::Value;
use std::collections::BTreeMap;

pub(super) struct Discussion<'a> {
    pub(super) out: &'a mut Text,
}

impl Discussion<'_> {
    pub(super) fn rule(&mut self, claim: &Value) {
        self.out.field("  Policy rule", &claim["rule"].plain());
        for source in claim["evidence"].rows() {
            self.evidence(source);
        }
    }

    pub(super) fn evidence(&mut self, source: &Value) {
        self.out.line(format!(
            "  {} · UTF-8 byte offset {} (zero-based in the Markdown body) — {}",
            source.word("document"),
            source["start"],
            source.word("quote")
        ));
    }

    pub(super) fn links(&mut self, result: &Value) {
        let mut grouped = BTreeMap::new();
        for link in result[REFERENCES].rows() {
            grouped.entry(link["target"].plain()).or_insert_with(Vec::new).push(link);
        }
        for links in grouped.values() {
            let target = Self::label(result, &links[0]["target"]);
            self.out.heading(&format!("Code for {target}"));
            for link in links {
                let location = Self::location(&link["anchor"], &link["status"]);
                self.out.line(format!(
                    "{location} · {} · link {}",
                    link["status"].word("state"),
                    link.word("id")
                ));
            }
        }
        self.notes(result);
    }

    fn label(result: &Value, target: &Value) -> String {
        if let Some(concept) = result["concepts"].get(target.word("concept")) {
            return concept["name"].plain();
        }
        result[ASSERTIONS].get(target.word("assertion")).map_or_else(
            || Self::step(target),
            |claim| claim["triple"].arrow(["subject", "predicate", "object"]),
        )
    }

    fn step(target: &Value) -> String {
        match target.get("step") {
            Some(step) => format!("{} / {}", step.word("flow"), step.word("step")),
            None => target.plain(),
        }
    }

    fn location(anchor: &Value, status: &Value) -> String {
        let path = anchor.word("path");
        let line = status["line"].as_u64().or_else(|| anchor["line"].as_u64());
        let Some(line) = line else { return path.to_owned() };
        let mut location = format!("{path}:{line}");
        if let Some(end) = anchor["end_line"].as_u64().filter(|n| *n > line) {
            location = format!("{location}-{end}");
        }
        if let Some(name) = anchor["declaration"].as_str() {
            location = format!("{location} {name}");
        }
        location
    }

    pub(super) fn read(&mut self, answer: &Value) {
        if answer["notes"].rows().is_empty() {
            self.out.line("No matching notes.");
            return;
        }
        self.out.revision(answer);
        self.notes(answer);
    }

    fn notes(&mut self, answer: &Value) {
        for note in answer["notes"].rows() {
            let target = Self::target(note);
            self.out.line(format!(
                "{} on {target} · note {} — {}",
                note.word("author"),
                note.word("id"),
                note.word("text")
            ));
        }
        if answer["notes_truncated"] == true {
            self.out.line("Read the remaining discussion with knowledge_notes.");
        }
    }

    fn target(note: &Value) -> String {
        let context = &note["context"];
        if context["triple"].present() {
            return context["triple"].arrow(["subject", "predicate", "object"]);
        }
        context["name"]
            .as_str()
            .filter(|s| !s.is_empty())
            .map_or_else(|| note["target"].plain(), str::to_owned)
    }
}
