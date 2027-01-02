//! List the choices once. Include the complete instructions on a direct read.
use super::text::{DESCRIPTION, Fields, INSTRUCTIONS, NO_MATCHES, Text};
use serde_json::Value;
use std::collections::BTreeSet;

pub(super) struct Catalog<'a> {
    pub(super) out: &'a mut Text,
}

impl Catalog<'_> {
    pub(super) fn show(&mut self, action: &str, answer: &Value, id: &str) {
        match action {
            "save" => self.out.line(format!("Saved {}", answer.word("id"))),
            "delete" => self.out.line(format!("Removed project definition {id}")),
            "search" => self.search(answer),
            "read" => self.definition(answer),
            _ => self.out.value(answer),
        }
    }

    fn definition(&mut self, answer: &Value) {
        if answer.is_array() {
            self.choices(answer.rows());
        } else if answer["stages"].is_array() {
            self.plan(answer);
        } else if answer[INSTRUCTIONS].is_string() {
            self.out.line(toolbox::reply::task(answer));
        } else {
            self.skill(answer, true);
        }
    }

    fn choices(&mut self, items: &[Value]) {
        let mut kind = "";
        for item in items {
            if item["body"].is_string() {
                self.skill(item, false);
                continue;
            }
            if item.word("kind") != kind {
                kind = item.word("kind");
                self.out.heading(kind);
            }
            self.entry(item, "");
        }
    }

    pub(super) fn entry(&mut self, item: &Value, category: &str) {
        let id = item["id"].plain();
        let title = item.word("title");
        let label = if title.is_empty() { item.word(DESCRIPTION) } else { title };
        let line = if label.is_empty() || label == id { id } else { format!("{id} — {label}") };
        let line = if category.is_empty() { line } else { format!("- [{category}] {line}") };
        self.label(item, line);
    }

    fn label(&mut self, item: &Value, mut line: String) {
        if item["tags"].present() {
            line = format!("{line} [{}]", item["tags"].plain());
        }
        if item["stale"] == true {
            line.push_str(" (stale)");
        }
        self.out.line(line);
    }

    pub(super) fn search(&mut self, answer: &Value) {
        let hits = answer["matches"].rows();
        if answer["ranking"] == "text" {
            self.out.line("Text search only.");
        }
        if hits.is_empty() {
            self.out.line(NO_MATCHES);
        }
        let mut excerpts = BTreeSet::new();
        for hit in hits {
            let category = hit["kind"].as_str().unwrap_or_else(|| hit.word("template"));
            self.entry(hit, category);
            if let Some(excerpt) = Self::excerpt(hit)
                && excerpts.insert(excerpt)
            {
                self.snippet(excerpt);
            }
        }
    }

    fn excerpt(item: &Value) -> Option<&str> {
        let id = item.word("id");
        let mut excerpt = item.word("excerpt");
        if item["kind"] == "workflow" {
            excerpt = excerpt.trim_start_matches(&format!("{id} · "));
        }
        let heading = excerpt.strip_prefix(&format!("{id} ")).unwrap_or(excerpt);
        let metadata = ["", id, item.word("title"), item.word(DESCRIPTION)];
        let tags = item["tags"].rows();
        let tags_only = excerpt.split_whitespace().all(|word| tags.iter().any(|tag| tag == word));
        (!metadata.contains(&heading) && !tags_only).then_some(excerpt)
    }

    fn snippet(&mut self, excerpt: &str) {
        let end = excerpt.floor_char_boundary(160);
        if end == excerpt.len() {
            self.out.line(format!("  {excerpt}"));
        } else {
            let at = excerpt[..end].rfind(' ').unwrap_or(end);
            self.out.line(format!("  {}…", &excerpt[..at]));
        }
    }

    pub(super) fn skill(&mut self, item: &Value, standalone: bool) {
        self.out.title(item);
        if standalone {
            self.metadata(item);
        }
        self.out.line(item.word("body"));
    }

    fn metadata(&mut self, item: &Value) {
        let summary = item.word(DESCRIPTION);
        if summary != item.word("title") && !item.word("body").contains(summary) {
            self.out.line(summary);
        }
        self.out.field("Tags", &item["tags"].plain());
        if item["preload"] == true {
            self.out.line("Preloaded");
        }
    }

    fn plan(&mut self, plan: &Value) {
        self.out.heading(plan.word("id"));
        self.out.line(plan.word(DESCRIPTION));
        for (i, stage) in plan["stages"].rows().iter().enumerate() {
            super::workflow::Stage(stage).describe(self.out, i + 1);
            for group in stage["groups"].rows() {
                self.group(group);
            }
        }
    }

    fn group(&mut self, group: &Value) {
        self.out.line(format!(
            "- {} ({}): {}",
            group.word("name"),
            group.word("context"),
            group.word("objective")
        ));
        self.out.field("  Tasks", &group["tasks"].plain());
        self.out.field("  Scope", &group["scope"].plain());
        if !group["publish"].is_null() {
            let publications = group["publish"].plain();
            self.out
                .field("  Publish", if publications.is_empty() { "none" } else { &publications });
        }
    }
}
