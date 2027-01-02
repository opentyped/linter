//! Keep navigation targets copyable and source lines intact.
use super::text::{ANNOTATIONS, Fields, NO_MATCHES, SOURCE_REVISION, Text};
use serde_json::Value;
use std::collections::BTreeSet;

#[derive(Default)]
pub(super) struct Code {
    out: Text,
    offset: u64,
    details: bool,
    explanation: &'static str,
}

impl Code {
    pub(super) fn new(offset: u64, details: bool) -> Self {
        Self { offset, details, ..Self::default() }
    }

    pub(super) fn show(mut self, action: &str, page: &Value, query: &str) -> String {
        let mut items = Self::entries(page);
        if items.is_empty() {
            self.empty(action);
        }
        let omitted = if action == "expand" { self.expand(&mut items) } else { None };
        self.items(&items, &query.trim().to_lowercase());
        self.out.line(self.explanation);
        self.out.line(page.word("notice"));
        self.continuation(page, omitted);
        self.out.finish()
    }

    fn entries(page: &Value) -> Vec<(&str, &Value)> {
        page["files"]
            .rows()
            .iter()
            .flat_map(|file| file["items"].rows().iter().map(move |item| (file.word("path"), item)))
            .collect()
    }

    // The index pages source and resolved uses before name matches, then groups by file.
    // Restore that order so the continuation begins at the first omitted item.
    fn expand(&self, items: &mut Vec<(&str, &Value)>) -> Option<u64> {
        items.sort_by_key(|(_, item)| match item.word("role") {
            "selected" => 0,
            "sibling" => 2,
            "possible" => 3,
            _ => 1,
        });
        if self.details {
            return None;
        }
        let first =
            items.iter().position(|(_, i)| matches!(i.word("role"), "sibling" | "possible"))?;
        items.truncate(first);
        Some(self.offset + first as u64)
    }

    fn continuation(&mut self, page: &Value, omitted: Option<u64>) {
        if let Some(offset) = omitted {
            self.out.line(format!(
                "For nearby declarations and name-only matches, repeat code_expand with details=true and offset={offset}."
            ));
        } else {
            self.out.next(page);
        }
    }

    fn empty(&mut self, action: &str) {
        self.out.line(match action {
            "impact" => "No indexed consumers or tests.",
            "outline" => "No entries.",
            "expand" => "No source found.",
            _ => NO_MATCHES,
        });
    }

    fn items(&mut self, items: &[(&str, &Value)], query: &str) {
        let mut revisions = BTreeSet::new();
        for &(path, item) in items {
            self.declaration(item, query);
            if let Some(hash) = item["revision"].as_str()
                && revisions.insert((path, hash))
            {
                self.out.field(SOURCE_REVISION, hash);
            }
            for note in item[ANNOTATIONS].rows() {
                self.out.field("Note", &note.plain());
            }
        }
    }

    fn declaration(&mut self, item: &Value, query: &str) {
        let target = item.word("target");
        let label = item.word("label");
        let prefix = self.prefix(item, query);
        let location = Self::location(item, target);
        if let Some(source) = item["source"].as_str() {
            self.out.line(format!("{prefix}{location}"));
            self.out.line(source);
        } else if label == target || label.is_empty() {
            self.out.line(format!("{prefix}{location}"));
        } else {
            self.out.line(format!("{prefix}{location}  {label}"));
        }
    }

    fn location(item: &Value, target: &str) -> String {
        if let Some(line) = item["line"].as_u64().filter(|n| !target.ends_with(&format!(":{n}"))) {
            if item["source"].is_string() {
                return format!("{target} (shown from line {line})");
            }
            return format!("{target} (line {line})");
        }
        target.to_owned()
    }

    fn prefix(&mut self, item: &Value, query: &str) -> &'static str {
        match item.word("role") {
            "match"
                if !item.word("label").to_lowercase().contains(query)
                    && !item.word("target").to_lowercase().contains(query) =>
            {
                self.explanation = "Candidate means neither the target nor the displayed label contains the full query. Use code_expand to check relevance.";
                "Candidate · "
            }
            "startup" => "Entry · ",
            "possible" => {
                self.explanation = "Possible use means only the name matched. Check the source to confirm a reference.";
                "Possible use · "
            }
            "consumer" => "Used by · ",
            "dependency" => "Uses · ",
            "sibling" => "Nearby · ",
            "directory" => "Directory · ",
            "test" => "Test · ",
            _ => "",
        }
    }
}
