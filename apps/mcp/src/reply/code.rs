//! Keep navigation targets copyable and source lines intact.
use super::text::{ANNOTATIONS, Fields, NO_MATCHES, SOURCE_REVISION, Text};
use serde_json::Value;

pub(super) struct Code<'a> {
    pub(super) out: &'a mut Text,
}

impl Code<'_> {
    pub(super) fn show(&mut self, action: &str, page: &Value, query: &str) {
        self.out.line(page.word("notice"));
        if page["files"].rows().is_empty() {
            self.empty(action);
        }
        let query = query.trim().to_lowercase();
        for file in page["files"].rows() {
            self.file(file, &query);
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

    fn file(&mut self, file: &Value, query: &str) {
        let mut revision = "";
        for item in file["items"].rows() {
            self.declaration(item, query);
            if let Some(hash) = item["revision"].as_str().filter(|hash| *hash != revision) {
                self.out.field(SOURCE_REVISION, hash);
                revision = hash;
            }
            for note in item[ANNOTATIONS].rows() {
                self.out.field("Note", &note.plain());
            }
        }
    }

    fn declaration(&mut self, item: &Value, query: &str) {
        let target = item.word("target");
        let label = item.word("label");
        let prefix = Self::prefix(item, query);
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
            return format!("{target} (line {line})");
        }
        target.to_owned()
    }

    fn prefix(item: &Value, query: &str) -> &'static str {
        match item.word("role") {
            "match"
                if !item.word("label").to_lowercase().contains(query)
                    && !item.word("target").to_lowercase().contains(query) =>
            {
                "Candidate · "
            }
            "startup" => "Entry · ",
            "possible" => "Possible use · ",
            "consumer" => "Used by · ",
            "dependency" => "Uses · ",
            "sibling" => "Nearby · ",
            "directory" => "Directory · ",
            "test" => "Test · ",
            _ => "",
        }
    }
}
