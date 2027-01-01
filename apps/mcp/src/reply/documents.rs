//! Document lists are for selection. Exact reads preserve the full Markdown.
use super::{
    catalog::Catalog,
    text::{DESCRIPTION, Fields, Text, WORKFLOW_ID},
};
use serde_json::Value;

pub(super) struct Documents<'a> {
    pub(super) out: &'a mut Text,
}

impl Documents<'_> {
    pub(super) fn show(&mut self, action: &str, answer: &Value) {
        match action {
            "search" => Catalog { out: self.out }.search(answer),
            "read" if answer["documents"].is_array() => self.list(&answer["documents"]),
            "read" => self.detail(answer),
            "save" | "append" => self.saved_document(answer),
            "templates_read" => self.templates(answer),
            "templates_create" | "templates_edit" | "templates_delete" => {
                self.template_change(action, answer);
            }
            _ => self.out.value(answer),
        }
    }

    fn list(&mut self, list: &Value) {
        if list.rows().is_empty() {
            self.out.line("No matching documents.");
        }
        for doc in list.rows() {
            let stale = if doc["stale"] == true { " (stale)" } else { "" };
            self.out.line(format!("{} — {}{stale}", doc.word("id"), doc.word("title")));
        }
    }

    fn detail(&mut self, answer: &Value) {
        let id = answer.word("id");
        self.out.line(format!("Document {id}"));
        self.out.field("Words", &answer["words"].plain());
        if answer.word("template") != id {
            self.out.field("Template", answer.word("template"));
        }
        self.out.revision(answer);
        if answer["location"] != "." {
            self.out.field("Location", answer.word("location"));
        }
        self.out.field("Files", &answer["files"].plain());
        self.out.field("Folders", &answer["folders"].plain());
        self.out.field("Workflow ID", &answer[WORKFLOW_ID].plain());
        self.review_state(answer);
        self.out.line(answer.word("body"));
    }

    fn review_state(&mut self, answer: &Value) {
        if answer["changed"].present() {
            self.out.field("Review changes", &answer["changed"].plain());
        } else if answer["stale"] == true {
            self.out.line("Stale — review the linked sources and template.");
        }
    }

    fn saved_document(&mut self, answer: &Value) {
        self.out.line(format!("Saved document {}", answer.word("id")));
        self.out.field("Words", &answer["words"].plain());
        self.out.revision(answer);
        self.review_state(answer);
    }

    fn templates(&mut self, answer: &Value) {
        if let Some(list) = answer.get("templates") {
            for template in list.rows() {
                self.out.line(format!("{} — {}", template.word("id"), template.word(DESCRIPTION)));
            }
        } else if let Some(current) = answer.get("current") {
            self.out.field("Origin", answer.word("origin"));
            self.out.revision(answer);
            self.template(current);
            if answer["builtin"] == *current {
                self.out.line("Matches the built-in template.");
            } else if answer["builtin"].present() {
                self.out.heading("Built-in version");
                self.template(&answer["builtin"]);
            }
        } else {
            self.template(answer);
        }
    }

    fn template(&mut self, item: &Value) {
        self.out.line(format!("{} — {}", item.word("id"), item.word(DESCRIPTION)));
        self.out.field("Shape", item.word("shape"));
        self.out.line(format!(
            "{}–{} files · {} characters maximum · folders {}",
            item["min_files"],
            item["max_files"],
            item["max_chars"],
            if item["folder_allowed"] == true { "allowed" } else { "excluded" }
        ));
        self.out.field("Sections", &item["sections"].plain());
        for rule in item["rules"].rows() {
            self.out.line(format!("- {}", rule.plain()));
        }
        self.out.section("Starter", &item["starter"]);
        self.out.section("Example", &item["example"]);
    }

    fn template_change(&mut self, tool: &str, answer: &Value) {
        let verb = match tool {
            "templates_create" => "Created",
            "templates_edit" => "Updated",
            _ => "Removed project",
        };
        let item = answer.get("current").unwrap_or(answer);
        self.out.line(format!("{verb} template {}", item.word("id")));
        self.out.revision(answer);
    }
}
