//! Annotations follow source membership without losing their identity or review history.
use super::{BANK, Server, answer, bank, rejected, tool};
use anyhow::{Context as _, Result};
use serde_json::{Value, json};
use std::fs;

#[test]
fn recover_notes() -> Result<()> {
    let project = bank("annotation-recovery")?;
    let root = project.path();
    let file = root.join("bank.py");
    let server = Server::start(root)?;
    let api = server.api();
    let draft = json!({"path":"bank.py","start_line":2,"group":"fees","note":"Check fees."});
    let saved = api.ask("POST", "annotations", &draft, 200)?;
    let id = saved["id"].to_string();
    let url = format!("annotations/{id}");
    let list = |path| api.ask("GET", path, &Value::Null, 200);
    fs::remove_file(&file)?;
    let gone = list(&url)?;
    assert_eq!(gone["stale"], true);
    assert_ne!(saved["revision"], gone["revision"]);
    assert_eq!(answer(root, &["read", &id])?, gone);
    assert_eq!(list("annotations")?, json!({"annotations":[]}));
    assert_eq!(answer(root, &["read", "--stale"])?, list("annotations")?);
    let recovery = "annotations?availability=unavailable";
    let archived = list(recovery)?;
    assert_eq!(archived, json!({"annotations":[gone]}));
    assert_eq!(answer(root, &["read", "--availability=unavailable"])?, archived);
    rejected(root, &["read", &id, "--availability=active"], "invalid_argument")?;
    let filter = json!({"availability":"unavailable","stale":true});
    assert_eq!(tool(&api, "read", &filter)?, archived);
    let invalid = api.ask("GET", "annotations?availability=all", &Value::Null, 400)?;
    assert_eq!(invalid["details"]["fields"][0]["field"], "availability");
    api.ask("POST", recovery, &draft, 404)?;
    fs::write(&file, BANK.replace("fee", "price"))?;
    let changed = list(&url)?;
    assert_eq!(changed["stale"], true);
    assert_eq!(list("annotations?availability=active")?, json!({"annotations":[changed]}));
    assert_eq!(list(recovery)?, json!({"annotations":[]}));
    let delete = json!({"revision":gone["revision"]});
    assert_eq!(api.ask("DELETE", &url, &delete, 409)?["reason"], "stale_revision");
    fs::write(file, BANK)?;
    assert_eq!(list("annotations")?, json!({"annotations":[saved]}));
    Ok(())
}

#[test]
fn filter_before_limits() -> Result<()> {
    let project = bank("annotation-limits")?;
    let root = project.path();
    fs::create_dir(root.join("archive"))?;
    fs::write(root.join("archive/fees.py"), BANK)?;
    let server = Server::start(root)?;
    let api = server.api();
    let mut draft = json!({"group":"fees","note":"fees","scope":"directory","path":"archive"});
    tool(&api, "save", &draft)?;
    draft["scope"] = json!("file");
    draft["path"] = json!("archive/fees.py");
    for _ in 0..6 {
        tool(&api, "save", &draft)?;
    }
    draft["path"] = json!("bank.py");
    draft["note"] = json!("📝".repeat(4000));
    let mut active = Vec::new();
    for _ in 0..3 {
        active.push(tool(&api, "save", &draft)?);
    }
    fs::write(root.join(".gitignore"), "archive/\n")?;
    active.sort_by_key(|item| item["id"].as_i64());
    let first = tool(&api, "read", &json!({}))?;
    assert_eq!(first, json!({"annotations":active[..2], "next":2}));
    let last = tool(&api, "read", &json!({"offset":2}))?;
    assert_eq!(last, json!({"annotations":[active[2]]}));
    let visible = tool(&api, "search", &json!({"query":"fees"}))?;
    let hits = visible["matches"].as_array().context("missing active hits")?;
    assert_eq!(hits.len(), 3);
    assert!(hits.iter().all(|hit| hit["path"] == "bank.py"));
    let query = json!({"query":"fees", "availability":"unavailable", "stale":true});
    let hidden = tool(&api, "search", &query)?;
    let hits = hidden["matches"].as_array().context("missing unavailable hits")?;
    assert_eq!(hits.len(), 6);
    assert!(hits.iter().all(|hit| hit["stale"] == true && hit["path"] != "bank.py"));
    let folder = json!({"path":"archive","availability":"unavailable"});
    assert_eq!(tool(&api, "read", &folder)?["annotations"][0]["scope"], "directory");
    fs::remove_file(root.join(".gitignore"))?;
    assert_eq!(tool(&api, "search", &query)?["matches"], json!([]));
    let restored = tool(&api, "read", &json!({"path":"archive"}))?;
    assert_eq!(restored["annotations"][0]["stale"], false);
    Ok(())
}
