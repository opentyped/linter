use anyhow::Result;
use arch::{Accepted, Arch};
use download::Cache;
use serde_json::{Value, json};
use std::path::Path;

pub(super) fn read(directory: &Path, cache: &Cache) -> Result<Value> {
    let arch = Arch::find(directory, cache)?;
    let project = directory.file_name().unwrap_or_default().to_string_lossy();
    let Some(arch) = arch else {
        return Ok(json!({"project":project,"locked":false,"accepted":[],"spec":"","specTree":[]}));
    };
    let accepted = arch.read::<Accepted>()?.unwrap_or_default();
    let problems = accepted
        .problems()
        .iter()
        .map(|p| json!({"rule":p.rule,"path":p.path,"message":p.message}))
        .collect::<Vec<_>>();
    let mut result = structure(arch.text());
    result["project"] = json!(project);
    result["locked"] = json!(arch.locked()?.is_ok());
    result["accepted"] = Value::Array(problems);
    Ok(result)
}

fn structure(text: &str) -> Value {
    match spec::syntax(text) {
        Ok(tree) => json!({"spec":text, "specTree":tree}),
        Err(error) => json!({"spec":text, "specTree":[], "specError":error.to_string()}),
    }
}

#[cfg(test)]
mod tests {
    use super::structure;
    use serde_json::json;

    #[test]
    fn nested_settings_keep_their_source_lines() {
        let text = r#"// one layer
layer "core" "src" {
    tree { file "*.rs" required=#true words=2 }
    /- deny "old"
    uses
}
"#;
        let data = structure(text);
        let layer = &data["specTree"][0];
        assert_eq!(layer["args"], json!(["core", "src"]));
        assert_eq!(layer["line"], 2);
        let children = &layer["children"];
        assert_eq!(children[1]["name"], "uses");
        let file = &children[0]["children"][0];
        assert_eq!(file["line"], 3);
        assert_eq!(file["props"], json!({"required":"true","words":"2"}));
    }

    #[test]
    fn syntax_failure_keeps_the_original_source() {
        let text = "layer {";
        let data = structure(text);
        assert_eq!(data["spec"], text);
        assert_eq!(data["specTree"], json!([]));
        assert!(data["specError"].as_str().is_some_and(|s| s.contains("arch.spec:")));
    }
}
