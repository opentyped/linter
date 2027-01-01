//! Project templates share a catalog with the portable defaults.
use anyhow::{Context as _, Result};
use serde_json::{Value, json};
use std::{fs, sync::Barrier, thread};
use store::docs::{self, CreateTemplate, Input};

fn outline() -> CreateTemplate {
    CreateTemplate {
        id: "design-review".into(),
        description: "Record a decision.".into(),
        starter: "# Decision\n## Options\n## Choice\n".into(),
        sections: vec!["Options".into(), "Choice".into()],
        rules: vec!["Compare tradeoffs under the same workload.".into()],
        max_chars: Some(64),
    }
}

#[test]
fn project_outline_requires_filled_sections_on_save() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    let created = serde_json::to_value(docs::create_template(root, outline())?)?;
    assert_eq!(created["max_chars"], 64);
    assert_eq!(created["rules"], json!(outline().rules));
    for id in ["design-review", "note"] {
        let before = docs::templates(root, Some(id))?;
        let duplicate =
            CreateTemplate { id: id.into(), description: "Replacement".into(), ..outline() };
        let error = docs::create_template(root, duplicate).unwrap_err();
        assert!(error.to_string().contains("already exists"));
        assert_eq!(docs::templates(root, Some(id))?, before);
    }
    assert_eq!(root.join(".stopslop/templates").read_dir()?.count(), 1);
    assert_eq!(docs::templates(root, Some("design-review"))?, created);
    let save = |body: String| {
        docs::save(
            root,
            Input {
                id: "decision".into(),
                template: outline().id,
                body,
                files: vec![],
                location: None,
                folders: vec![],
                workflow_id: None,
                revision: None,
            },
        )
    };
    save(outline().starter).unwrap_err();
    save(format!("{DECISION}{}", "x".repeat(64))).unwrap_err();
    save(DECISION.into())?;
    Ok(())
}

#[test]
fn optional_fields_default_to_project_outline_limits() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let input = serde_json::from_value(json!({
        "id":"memo", "description":"Project memo", "starter":"# Memo"
    }))?;
    let template = serde_json::to_value(docs::create_template(dir.path(), input)?)?;
    assert_eq!(template["sections"], json!([]));
    assert_eq!(template["rules"], json!([]));
    assert_eq!(template["max_chars"], 100_000);
    assert_eq!(template["min_files"], 0);
    assert_eq!(template["max_files"], 100);
    assert_eq!(template["folder_allowed"], true);
    Ok(())
}

#[test]
fn invalid_outlines_leave_the_catalog_unchanged() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    let before: Value = docs::templates(root, None)?;
    for input in [
        CreateTemplate { id: "bad/id".into(), ..outline() },
        CreateTemplate { description: " ".into(), ..outline() },
        CreateTemplate { max_chars: Some(0), ..outline() },
        CreateTemplate { max_chars: Some(100_001), ..outline() },
        CreateTemplate { max_chars: Some(5), ..outline() },
        CreateTemplate { rules: vec![" ".into()], ..outline() },
        CreateTemplate { rules: vec!["One".into(), "One".into()], ..outline() },
        CreateTemplate { rules: vec!["Two\nlines".into()], ..outline() },
        CreateTemplate { rules: vec!["é".repeat(1001)], ..outline() },
        CreateTemplate { rules: (0..101).map(|i| i.to_string()).collect(), ..outline() },
        CreateTemplate { sections: vec![String::new()], ..outline() },
        CreateTemplate { sections: vec!["Options".into(), "Options".into()], ..outline() },
        CreateTemplate { starter: "# Title\n## Choice\n## Options".into(), ..outline() },
        CreateTemplate { starter: "# Title\n## Options\n```\n## Choice\n```".into(), ..outline() },
    ] {
        docs::create_template(root, input).unwrap_err();
    }
    assert_eq!(docs::templates(root, None)?, before);
    Ok(())
}

const HEADER: &str =
    "# Text positions\n\n## Entities\n\n| Entity | Definition | Parts |\n| --- | --- | --- |\n";
const LINE: &str = "|`Line`|One source line number.|—|";
const LINES: &str = "| `Lines` | An inclusive range of source lines. | `Line` |";

fn concepts(body: &str) -> Result<Input> {
    Ok(serde_json::from_value(json!({"id":"positions","template":"concepts","body":body}))?)
}

#[test]
fn templates_supply_authoring_rules_and_a_checked_concepts_example() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    let catalog = docs::templates(root, None)?;
    let templates = catalog["templates"].as_array().context("missing templates")?;
    assert!(templates.iter().any(|template| template["id"] == "concepts"));
    for template in templates {
        assert!(template["rules"].as_array().is_some_and(|rules| !rules.is_empty()));
        if template["id"] == "concepts" {
            assert_eq!(template["shape"], "entities");
            assert_eq!(template["sections"], json!(["Entities"]));
            let starter = template["starter"].as_str().context("missing starter")?;
            docs::save(root, concepts(starter)?).unwrap_err();
            let example = template["example"].as_str().context("missing example")?;
            docs::save(root, concepts(example)?)?;
        } else {
            assert_eq!(template["shape"], "sections");
        }
    }
    Ok(())
}

#[test]
fn concepts_require_an_ordered_table_of_distinct_entities_and_existing_parts() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    for bad in [
        String::new(),
        "File processing begins at the root.".into(),
        "| `X` | | — |".into(),
        "| `X` | Term | |".into(),
        "| `X` | Term | - |".into(),
        "| `X` | Term | `X` |".into(),
        "| File | Term | — |".into(),
        "| ` ` | Term | — |".into(),
        "| `**` | Term | — |".into(),
        "| `Foo Bar` | Term | — |".into(),
        "| `Foo,Bar` | Term | — |".into(),
        "| `X` | Term | — | More |".into(),
        format!("    {LINE}"),
        format!("\t{LINE}"),
        format!("{LINE}\n{LINE}"),
        format!("{LINES}\n{LINE}"),
        format!("{LINE}\n{LINES}\n## Decisions\nDetails."),
        format!("{LINE}\n\n{LINES}"),
        format!("{LINE}\n| `Lines` | Range | `Line`, `Line` |"),
        format!("{LINE}\n| `Lines` | Range | `Line`, `Span` |"),
    ] {
        let err = docs::save(root, concepts(&format!("{HEADER}{bad}"))?).unwrap_err();
        let failure = error::Error::from(err);
        assert_eq!(failure.kind, error::Kind::InvalidArgument, "{bad}");
        assert_eq!(serde_json::to_value(failure)?["details"]["fields"][0]["field"], "body");
    }
    let valid = format!("{HEADER}{LINE}\n{LINES}\n");
    for bad in [
        format!("```\n{valid}```"),
        valid.replace("# Text positions", "# "),
        valid.replace("## Entities", "    ## Entities"),
        valid.replace("## Entities", "## Entities\nA paragraph."),
        valid.replace("Definition", "Implementation"),
        valid.replace("| --- |", "\n| --- |"),
    ] {
        docs::save(root, concepts(&bad)?).unwrap_err();
    }
    assert_eq!(docs::read(root, None, None, None, None)?["documents"], json!([]));
    let body = format!("\n{valid}| `text::位置` | Text position. | `Line`, `Lines` |\n\n");
    let saved = docs::save(root, concepts(&body.replace('\n', "\r\n"))?)?;
    assert!(!saved.summary.stale);
    Ok(())
}

const DECISION: &str = "# Decision\n## Options\nA or B\n## Choice\nA";

#[test]
fn concurrent_appends_validate_the_combined_text() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    let mut template = serde_json::to_value(docs::create_template(root, outline())?)?;
    let id = "workflows/7";
    let input = json!({"id":id, "template":outline().id, "body":DECISION});
    docs::save(root, serde_json::from_value(input)?)?;
    let ready = Barrier::new(2);
    let append = |text| {
        ready.wait();
        docs::append(root, id, text)
    };
    thread::scope(|scope| {
        let first = scope.spawn(|| append("First"));
        append("Second")?;
        first.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic))
    })?;
    let read = || docs::read(root, Some(id), None, None, None);
    let saved = read()?;
    let added = saved["body"].as_str().and_then(|s| s.strip_prefix(DECISION));
    assert!(matches!(added, Some("\nFirst\nSecond" | "\nSecond\nFirst")));
    docs::append(root, id, "One line too many").unwrap_err();
    assert_eq!(read()?, saved);
    template["max_chars"] = json!(40);
    fs::write(
        root.join(".stopslop/templates/design-review.yml"),
        serde_saphyr::to_string(&template)?,
    )?;
    let error = error::Error::from(docs::append(root, id, "x").unwrap_err());
    assert_eq!(error.reason.as_deref(), Some(docs::STALE_DOCUMENT));
    assert_eq!(read()?["revision"], saved["revision"]);
    Ok(())
}
