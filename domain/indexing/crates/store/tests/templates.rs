//! Project templates share a catalog with the portable defaults.
use anyhow::Result;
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
