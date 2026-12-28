//! Project templates share a catalog with the portable defaults.
use anyhow::{Context as _, Result};
use rusqlite::Connection;
use serde_json::{Value, json};
use std::{fs, path::Path};
use store::docs::{self, CreateTemplate, Input};

fn seed(root: &Path) -> Result<Vec<String>> {
    fs::create_dir_all(root.join("stopslop"))?;
    let mut db = Connection::open(root.join("stopslop/stopslop.db"))?;
    let tx = db.transaction()?;
    let added = docs::seed_in(&tx)?;
    tx.commit()?;
    Ok(added)
}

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
fn project_outline_survives_reseed_and_requires_filled_sections_on_save() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    docs::create_template(root, outline()).unwrap_err();
    seed(root)?;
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
    assert!(seed(root)?.is_empty());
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
                revision: None,
            },
        )
    };
    save(outline().starter).unwrap_err();
    let filled = "# Decision\n## Options\nA or B\n## Choice\nA";
    save(format!("{filled}{}", "x".repeat(64))).unwrap_err();
    save(filled.into())?;
    Ok(())
}

#[test]
fn optional_fields_default_to_project_outline_limits() -> Result<()> {
    let dir = tempfile::tempdir()?;
    seed(dir.path())?;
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
    seed(root)?;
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
fn reseeding_reviews_old_concepts_without_replacing_custom_templates_or_text() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    seed(root)?;
    let db = Connection::open(root.join("stopslop/stopslop.db"))?;
    let old = json!({
        "id":"concepts", "max_chars":100_000, "min_files":0, "max_files":100, "package_allowed":true,
        "description":"Responsibilities, composition, dependency order and design decisions.",
        "sections":["1. The concepts","2. How the smaller make the larger","3. The order",
                    "4. Main flows","5. Where cases differ","Decided"],
        "starter":"# Concepts\n\n## 1. The concepts\n\n## 2. How the smaller make the larger\n\n## 3. The order\n\n## 4. Main flows\n\n## 5. Where cases differ\n\n## Decided\n"
    });
    let replace = "UPDATE docs_templates SET content = ?1 WHERE id = 'concepts'";
    let mut custom = old.clone();
    custom["max_chars"] = json!(4000);
    db.execute(replace, [custom.to_string()])?;
    assert!(seed(root)?.is_empty());
    assert_eq!(docs::templates(root, Some("concepts"))?["max_chars"], 4000);
    db.execute(replace, [old.to_string()])?;
    let essay = old["starter"].as_str().context("starter")?.replace("\n\n", "\nText\n\n") + "Text";
    let before = serde_json::to_value(docs::save(root, concepts(&essay)?)?)?;
    assert_eq!(before["stale"], false);
    assert!(seed(root)?.is_empty());
    let current = docs::read(root, Some("positions"), None, None, None)?;
    assert_eq!(current["body"], essay);
    assert_eq!(current["stale"], true);
    assert_eq!(current["changed"], json!([]));
    assert!(current["template_violation"].as_str().is_some_and(|s| s.contains("Entities")));
    assert_eq!(docs::stale(root)?.len(), 1);
    assert_eq!(docs::read(root, None, None, Some(false), None)?["documents"], json!([]));
    assert_eq!(docs::read(root, None, None, Some(true), None)?["documents"][0]["id"], "positions");
    assert_eq!(current["revision"], before["revision"]);
    let mut update = concepts(&format!("{HEADER}{LINE}\n{LINES}"))?;
    update.revision = Some(current["revision"].as_str().context("revision")?.into());
    docs::save(root, update)?;
    assert!(seed(root)?.is_empty());
    assert!(docs::stale(root)?.is_empty());
    Ok(())
}

#[test]
fn templates_supply_authoring_rules_and_a_checked_concepts_example() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    seed(root)?;
    let catalog = docs::templates(root, None)?;
    for template in catalog["templates"].as_array().context("missing templates")? {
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
    seed(root)?;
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
