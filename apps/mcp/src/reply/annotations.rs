//! List the note and its location. Individual reads carry the hashes needed for edits.
use super::text::{ANNOTATIONS, Fields, SOURCE_REVISION, Text, WORKFLOW_ID};
use serde_json::Value;

pub(super) struct Annotations<'a> {
    pub(super) out: &'a mut Text,
}

impl Annotations<'_> {
    pub(super) fn show(&mut self, action: &str, answer: &Value) {
        match action {
            "delete" => self.out.line(format!("Deleted annotation {}", answer["id"])),
            "save" => {
                self.out.line(format!("Saved annotation {}", answer["id"]));
                self.out.revision(answer);
            }
            "search" => self.list(&answer["matches"]),
            "read" if answer[ANNOTATIONS].is_array() => self.list(&answer[ANNOTATIONS]),
            "read" if answer["id"].is_null() => {
                self.out.line(format!("{} {}", answer.word("scope"), answer.word("path")));
                self.out.field(SOURCE_REVISION, answer.word("source_revision"));
            }
            _ => self.annotation(answer, true),
        }
    }

    fn list(&mut self, items: &Value) {
        if items.rows().is_empty() {
            self.out.line("No annotations found.");
        }
        for item in items.rows() {
            self.annotation(item, false);
        }
    }

    fn path(item: &Value) -> String {
        let mut path = item.word("path").to_owned();
        if let Some(start) = item["start_line"].as_u64() {
            path.push(':');
            path.push_str(&start.to_string());
            if let Some(end) = item["end_line"].as_u64().filter(|n| *n != start) {
                path.push('-');
                path.push_str(&end.to_string());
            }
        } else if item["scope"] == "directory" {
            path.push('/');
        }
        path
    }

    fn annotation(&mut self, item: &Value, full: bool) {
        let path = Self::path(item);
        let stale = if item["stale"] == true { " · stale" } else { "" };
        self.out.line(format!("#{} {path} · {}{stale}", item["id"].plain(), item.word("group")));
        self.out.line(item["note"].as_str().unwrap_or_else(|| item.word("excerpt")));
        if full {
            self.out.field("Workflow", &item[WORKFLOW_ID].plain());
            self.out.revision(item);
            self.out.field(SOURCE_REVISION, item.word("source_revision"));
        }
    }
}
