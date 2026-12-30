//! Document review through the same tools available to an agent.
use super::{Agent, empty_repository, item, made};
use anyhow::{Context as _, Result};
use serde_json::{Value, json};
use std::{
    fs::{create_dir_all, remove_file, write},
    path::Path,
};

pub(super) const GOAL: &str = "# Goal\n\
    ## Business case\nClerks reconcile transfers by hand and miss duplicates.\n\
    ## Essential now\nClerks can trace each transfer by ID.\n\
    ## Exclusions\nNo loans.\n\
    ## Economics\nTransfer fees fund the service.\n\
    ## Growth\nAt 100 transfers a day, import bank statements to flag duplicates.\n\
    ## Vision\nClerks close the books each day without manual checks.";
const OBJECTIVE: &str =
    "# Transfers\n\n## Outcome\nRecord transfers.\n\n## Acceptance\nEach has an ID.\n";
const PROCESS: &str = "# Review\n\n## Steps\nRead the ledger.\n\n## Checks\nVerify the balance.\n";

fn note() -> Value {
    json!({"id":"api/auth","template":"note","body":"Check the caller.","files":["bank.py"]})
}

fn invalid(agent: &mut Agent, args: &Value) -> Result<()> {
    let (message, failed) = agent.call("docs_save", args)?;
    assert!(failed && !message.trim().is_empty(), "{args}: {message}");
    Ok(())
}

#[test]
fn setup_offers_templates_and_accepts_a_goal_before_source_exists() -> Result<()> {
    let place = empty_repository("docs-setup")?;
    let mut agent = Agent::at(&place)?;
    let page = agent.reply("docs_read", &json!({}))?;
    assert_eq!(page["documents"], json!([]));
    assert!(page.get("templates").is_none());
    let page = agent.reply("docs_templates_read", &json!({}))?;
    assert!(page.get("documents").is_none());
    check_templates(&page)?;
    let template = agent.reply("docs_templates_read", &json!({"id":"goal"}))?;
    assert!(template["example"].as_str().is_some_and(|s| s.starts_with("# Goal\n")));
    let goal = json!({"id":"goal","template":"goal","body":GOAL,"files":[]});
    let mut wrong = goal.clone();
    wrong["body"] = json!(GOAL.replace("# Goal", "# Transfers"));
    invalid(&mut agent, &wrong)?;
    let saved = agent.reply("docs_save", &goal)?;
    let words = GOAL.split_whitespace().count();
    assert_eq!(saved["words"], words);
    let docs = agent.reply("docs_read", &json!({}))?;
    assert_eq!(docs["documents"][0]["words"], words);
    assert_eq!(saved["files"], json!([]));
    assert_eq!(saved.get("folders"), Some(&json!([])));
    assert_eq!(saved["stale"], false);
    assert_eq!(agent.reply("docs_read", &json!({"id":"goal.md"}))?, saved);
    assert!(!place.join(".stopslop/stopslop.spec").exists());
    Ok(())
}

fn check_templates(page: &Value) -> Result<()> {
    let templates = page["templates"].as_array().context("missing templates")?;
    for (id, min, max, chars) in [
        ("goal", 0, 100, 100_000),
        ("concepts", 0, 100, 100_000),
        ("requirements", 0, 100, 100_000),
        ("use-case", 0, 100, 900),
        ("objective", 0, 100, 100_000),
        ("process", 0, 100, 100_000),
        ("note", 1, 1, 2000),
    ] {
        let template =
            templates.iter().find(|t| t["id"] == id).with_context(|| format!("missing {id}"))?;
        assert_eq!(template["folder_allowed"], id != "note");
        assert_eq!(template["min_files"], min);
        assert_eq!(template["max_files"], max);
        assert_eq!(template["max_chars"], chars);
        assert!(template["description"].is_string());
        assert!(template["starter"].is_string());
        assert!(template["sections"].is_array());
    }
    Ok(())
}

#[test]
fn standalone_documents_have_no_source_dependencies() -> Result<()> {
    let place = empty_repository("docs-independent")?;
    let mut agent = Agent::at(&place)?;
    agent.refused("docs_templates_read", &json!({"id":"missing"}), "unknown")?;
    let (text, failed) = agent.call("docs_templates_read", &json!({"extra":"private-value"}))?;
    assert!(failed && text.contains("unknown"));
    assert!(!text.contains("private-value"));
    let error: Value = serde_json::from_str(&text)?;
    assert_eq!(error["kind"], "invalid_argument");
    assert_eq!(error["details"]["fields"][0]["field"], "extra");
    for (id, body) in [("process", PROCESS), ("objective", OBJECTIVE)] {
        let template = agent.reply("docs_templates_read", &json!({"id":id}))?;
        assert_eq!(template["id"], id);
        let doc = agent.reply("docs_save", &json!({"id":id,"template":id,"body":body}))?;
        assert_eq!(doc["files"], json!([]));
        assert!(doc["folders"] == json!([]));
    }
    write(place.join("new.py"), "pass")?;
    assert_eq!(agent.reply("docs_read", &json!({"stale":true}))?["documents"], json!([]));
    Ok(())
}

#[test]
fn templates_enforce_sections_body_and_file_limits() -> Result<()> {
    let place = empty_repository("docs-templates")?;
    write(place.join("bank.py"), "balance = 1")?;
    write(place.join("fees.py"), "fee = 0")?;
    let mut agent = Agent::at(&place)?;
    let requirement = agent.reply("docs_templates_read", &json!({"id":"use-case"}))?;
    let example = requirement["example"].as_str().context("missing use case")?;
    for (id, body, missing) in [
        ("use-case", example, "# Transfer\n## What\nSend funds.\n## Why\nSettle a bill."),
        ("objective", OBJECTIVE, "# Transfers\n\n## Outcome\nRecord transfers."),
        ("process", PROCESS, "# Review\n\n## Steps\nRead the ledger."),
        ("note", "Check the caller.", "   "),
    ] {
        let mut args = json!({"id":id,"template":id,"body":body,"files":[]});
        if id == "note" {
            invalid(&mut agent, &args)?;
        }
        args["files"] = json!(["bank.py"]);
        args["body"] = json!(missing);
        invalid(&mut agent, &args)?;
        args["body"] = json!(body);
        let saved = agent.reply("docs_save", &args)?;
        assert_eq!(saved["template"], id);
        assert_eq!(saved["body"].as_str().context("missing body")?.trim(), body.trim());
    }
    let mut args = note();
    args["files"] = json!(["bank.py", "fees.py"]);
    invalid(&mut agent, &args)?;
    args["files"] = json!(["bank.py"]);
    args["body"] = json!("😀".repeat(2001));
    let (message, failed) = agent.call("docs_save", &args)?;
    assert!(failed);
    let error: Value = serde_json::from_str(&message)?;
    assert_eq!(error["kind"], "invalid_argument");
    assert_eq!(error["details"]["fields"][0]["field"], "body");
    args["body"] = json!("x".repeat(2000));
    agent.reply("docs_save", &args)?;
    Ok(())
}

#[test]
fn structured_documents_accept_the_limits_but_reject_one_more() -> Result<()> {
    let place = empty_repository("docs-limits")?;
    let mut agent = Agent::at(&place)?;
    let files: Vec<_> = (0..101).map(|i| format!("part{i}.py")).collect();
    for file in &files {
        write(place.join(file), "balance = 1")?;
    }
    let mut args = json!({"id":"review","template":"process","body":PROCESS,"files":files});
    invalid(&mut agent, &args)?;
    args["files"] = json!(&files[..100]);
    let body = format!("{PROCESS}{}", "x".repeat(100_000 - PROCESS.len()));
    args["body"] = json!(format!("{body}x"));
    invalid(&mut agent, &args)?;
    args["body"] = json!(body);
    let saved = agent.reply("docs_save", &args)?;
    assert_eq!(saved["files"].as_array().context("missing files")?.len(), 100);
    Ok(())
}

#[test]
fn traversal_is_refused_for_document_ids_and_source_files() -> Result<()> {
    let place = empty_repository("docs-paths")?;
    write(place.join("bank.py"), "balance = 1")?;
    let mut agent = Agent::at(&place)?;
    for id in ["../auth", "api/../auth"] {
        let mut args = note();
        args["id"] = json!(id);
        invalid(&mut agent, &args)?;
        let (message, failed) = agent.call("docs_read", &json!({"id":id}))?;
        assert!(failed, "{message}");
    }
    let mut args = note();
    args["files"] = json!(["../docs-paths/bank.py"]);
    invalid(&mut agent, &args)?;
    agent.refused("docs_read", &json!({"path":"../docs-paths/bank.py"}), "path")?;
    assert_eq!(agent.reply("docs_read", &json!({}))?["documents"], json!([]));
    Ok(())
}

#[test]
fn review_tracks_live_bytes_including_deletion_and_revert() -> Result<()> {
    let place = empty_repository("docs-live")?;
    let source = place.join("bank.py");
    write(&source, "balance = 1")?;
    write(place.join("fees.py"), "fee = 0")?;
    let mut agent = Agent::at(&place)?;
    let saved = agent.reply("docs_save", &note())?;
    let read = json!({"id":"api/auth.md"});
    assert_eq!(agent.reply("docs_read", &read)?, saved);
    assert_eq!(saved["stale"], false);
    assert_eq!(saved["changed"], json!([]));
    assert!(saved["revision"].as_str().is_some_and(|s| !s.is_empty()));
    let filter = json!({"path":"bank.py","stale":true});
    assert_eq!(agent.reply("docs_read", &filter)?["documents"], json!([]));
    write(&source, "balance = 2")?;
    let revision = check_edit(&mut agent, &read, &filter, &saved)?;
    remove_file(&source)?;
    let deleted = agent.reply("docs_read", &read)?;
    assert_eq!(deleted["changed"], json!(["bank.py"]));
    assert_eq!(deleted["stale"], true);
    assert_ne!(deleted["revision"], revision);
    write(&source, "balance = 1")?;
    let reverted = agent.reply("docs_read", &read)?;
    assert_eq!(reverted["stale"], false);
    assert_eq!(reverted["changed"], json!([]));
    Ok(())
}

fn check_edit(agent: &mut Agent, read: &Value, filter: &Value, saved: &Value) -> Result<Value> {
    let mut summary = agent.reply("docs_read", read)?;
    assert_eq!(summary["changed"], json!(["bank.py"]));
    assert_eq!(summary["stale"], true);
    assert_ne!(summary["revision"], saved["revision"]);
    let body = summary.as_object_mut().context("missing document")?.remove("body");
    assert_eq!(body.as_ref(), Some(&saved["body"]));
    assert!(summary["title"].is_string());
    assert_eq!(summary.get("folders"), Some(&json!([])));
    assert_eq!(agent.reply("docs_read", filter)?["documents"], json!([summary]));
    let other = agent.reply("docs_read", &json!({"path":"fees.py"}))?;
    assert_eq!(other["documents"], json!([]));
    Ok(summary["revision"].take())
}

#[test]
fn review_requires_the_latest_document_and_file_revision() -> Result<()> {
    let place = empty_repository("docs-revisions")?;
    let source = place.join("bank.py");
    write(&source, "balance = 1")?;
    let mut agent = Agent::at(&place)?;
    let mut args = note();
    let first = agent.reply("docs_save", &args)?;
    args["body"] = json!("Check each caller.");
    let (text, failed) = agent.call("docs_save", &args)?;
    let duplicate: Value = serde_json::from_str(&text)?;
    assert!(failed && text.contains("revision"));
    assert_eq!(duplicate["kind"], "already_exists");
    assert_eq!(duplicate["reason"], "missing_revision");
    assert_eq!(duplicate["details"]["metadata"]["id"], "api/auth");
    args["revision"].clone_from(&first["revision"]);
    let second = agent.reply("docs_save", &args)?;
    args["body"] = json!("Check every transfer.");
    let (text, failed) = agent.call("docs_save", &args)?;
    let conflict: Value = serde_json::from_str(&text)?;
    assert!(failed && text.contains("revision"));
    assert_eq!(conflict["kind"], "aborted");
    assert_eq!(conflict["reason"], "stale_revision");
    assert_eq!(conflict["details"]["metadata"]["id"], "api/auth");
    args["revision"].clone_from(&second["revision"]);
    write(&source, "balance = 2")?;
    agent.refused("docs_save", &args, "revision")?;
    let latest = agent.reply("docs_read", &json!({"id":"api/auth"}))?;
    assert_eq!(latest["body"], second["body"]);
    assert_eq!(latest["stale"], true);
    args["revision"].clone_from(&latest["revision"]);
    let reviewed = agent.reply("docs_save", &args)?;
    assert_eq!(reviewed["stale"], false);
    assert_eq!(reviewed["changed"], json!([]));
    Ok(())
}

#[test]
fn rebuilding_the_code_index_preserves_the_review_baseline() -> Result<()> {
    let place = made("docs-reindex")?;
    let mut agent = Agent::at(&place)?;
    let target = json!({"targets":["bank.py:1"]});
    let before = agent.reply("code_impact", &target)?;
    assert!(item(&before, "consumer")?["label"].as_str().is_some_and(|s| s.contains("pay")));
    let saved = agent.reply("docs_save", &note())?;
    let changed = "def save(amount):\n    return amount\n\n\ndef refund():\n    return save(2)\n";
    write(place.join("bank.py"), changed)?;
    let after = agent.reply("code_impact", &target)?;
    assert!(item(&after, "consumer")?["label"].as_str().is_some_and(|s| s.contains("refund")));
    drop(agent);

    let mut fresh = Agent::at(&place)?;
    let doc = fresh.reply("docs_read", &json!({"id":"api/auth"}))?;
    assert_eq!(doc["body"], saved["body"]);
    assert_eq!(doc["files"], saved["files"]);
    assert_eq!(doc["stale"], true);
    assert_eq!(doc["changed"], json!(["bank.py"]));
    Ok(())
}

#[test]
fn a_stale_document_blocks_submission_until_review() -> Result<()> {
    check_finish("docs-finish", note(), "bank.py", "bank.py", "Payment callers reviewed.")
}

#[test]
fn a_new_folder_file_blocks_submission_until_review() -> Result<()> {
    let revised = format!("{PROCESS}Review refunds too.");
    check_finish("docs-folder-finish", folder_doc(), "apps/bank/fees/src/refund.rs", BANK, &revised)
}

fn check_finish(
    name: &str,
    mut args: Value,
    path: &str,
    dependency: &str,
    body: &str,
) -> Result<()> {
    let place = made(name)?;
    folders(&place)?;
    let mut agent = Agent::at(&place)?;
    let outputs = json!({
        "guide":{"type":"document","template":args["template"],"description":"Reviewed guide."}
    });
    let task = super::task("review/bank", &outputs);
    agent.reply("catalog_save", &json!({"item":task}))?;
    let original = agent.reply("docs_save", &args)?;
    write(place.join(path), if path == "bank.py" { "balance = 2" } else { "pub fn refund() {}" })?;
    let run = agent.start_flow(&json!([{"name":"review","groups":[
        {"name":"guide","objective":"Check the guide.","tasks":["review/bank"]}
    ]}]))?;
    let review = &run["stages"][0];
    let assignment = &review["assignments"][0]["id"];
    let brief = agent.claim(assignment, "writer")?;
    let id = args["id"].as_str().context("missing document id")?.to_owned();
    let mut submit = json!({"assignment":assignment,"position":brief["position"],
                            "outputs":{"guide":id}});
    agent.refused("workflow_submit", &submit, &format!("document {id}"))?;
    submit["outputs"] = json!({});
    submit["omitted"] = json!({"guide":"Skip review."});
    agent.refused("workflow_submit", &submit, "optional")?;
    let progress = agent.reply("workflow_status", &json!({"run":run["id"]}))?;
    let current = &progress["stages"][0]["assignments"][0];
    assert_eq!(current["status"], "active");
    let attempts = current["tasks"][0]["attempts"].as_array().context("attempts")?;
    assert_eq!(attempts.len(), 2);
    assert!(attempts.iter().all(|a| a["verdict"] == "rejected"));

    let read = json!({"assignment":assignment,"id":id});
    let stale = agent.reply("docs_read", &read)?;
    assert_eq!(stale["changed"], json!([dependency]));
    args["assignment"].clone_from(assignment);
    args["revision"].clone_from(&stale["revision"]);
    args["body"] = json!(body);
    assert_eq!(agent.reply("docs_save", &args)?["stale"], false);
    let corrected = json!({"assignment":assignment,"position":brief["position"],
                           "outputs":{"guide":id}});
    agent.reply("workflow_submit", &corrected)?;
    let finished = agent.finish_stage(review, &json!({"guide":"Checked the changed source."}))?;
    assert_eq!(finished["status"], "review");
    let untouched = agent.reply("docs_read", &json!({"id":id}))?;
    assert_eq!(untouched["body"], original["body"]);
    assert_eq!(untouched["stale"], true);
    Ok(())
}

const BANK: &str = "apps/bank";
const NESTED: &str = "apps/bank/fees";
const LIB: &str = "apps/bank/src/lib.rs";
const SOURCE: &str = "pub fn balance() -> u32 { 1 }\n";

fn folders(place: &Path) -> Result<()> {
    for (directory, name) in [(BANK, "bank"), (NESTED, "fees")] {
        let root = place.join(directory);
        create_dir_all(root.join("src"))?;
        let manifest =
            format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n");
        write(root.join("Cargo.toml"), manifest)?;
        write(root.join("src/lib.rs"), SOURCE)?;
    }
    write(place.join(".gitignore"), "/apps/bank/generated/\n")?;
    create_dir_all(place.join("apps/bank/generated"))?;
    Ok(())
}

fn folder_doc() -> Value {
    json!({"id":"payments","template":"process","body":PROCESS,"files":[],"folders":[BANK]})
}

#[test]
fn folder_picker_lists_visible_directories() -> Result<()> {
    let place = empty_repository("docs-folders")?;
    folders(&place)?;
    write(place.join("bank.py"), "balance = 1")?;
    let mut agent = Agent::at(&place)?;
    let page = agent.reply("docs_read", &json!({}))?;
    let available = page["folders"].as_array().context("missing folders")?;
    for folder in [".", "apps", BANK, NESTED, "apps/bank/fees/src"] {
        assert!(available.contains(&json!(folder)), "{available:?}");
    }
    assert!(!available.contains(&json!("apps/bank/generated")));
    Ok(())
}

#[test]
fn folder_associations_can_include_other_files() -> Result<()> {
    let place = empty_repository("docs-mixed")?;
    folders(&place)?;
    write(place.join("bank.py"), "balance = 1")?;
    let mut agent = Agent::at(&place)?;

    let mut args = note();
    args["folders"] = json!([BANK]);
    invalid(&mut agent, &args)?;
    let mut process = folder_doc();
    process["folders"] = json!([LIB]);
    invalid(&mut agent, &process)?;
    let saved = agent.reply("docs_save", &folder_doc())?;
    assert_eq!(saved["folders"], json!([BANK]));
    assert_eq!(saved["files"], json!([]));
    assert_eq!(agent.reply("docs_read", &json!({"id":"payments"}))?, saved);

    let mut objective =
        json!({"id":"fees","template":"objective","body":OBJECTIVE,"files":[],"folders":[NESTED]});
    let fees = agent.reply("docs_save", &objective)?;
    assert_eq!(fees["folders"], json!([NESTED]));
    for filter in [json!({"folder":BANK}), json!({"path":LIB})] {
        let page = agent.reply("docs_read", &filter)?;
        let docs = page["documents"].as_array().context("missing documents")?;
        assert_eq!(docs.len(), 1);
        assert_eq!(docs[0]["id"], "payments");
        assert_eq!(docs[0]["folders"], json!([BANK]));
    }
    objective["revision"].clone_from(&fees["revision"]);
    objective["body"] = json!(format!("{OBJECTIVE}Verify the bank balance."));
    objective["files"] = json!(["bank.py"]);
    let mixed = agent.reply("docs_save", &objective)?;
    assert_eq!(mixed["files"], json!(["bank.py"]));
    assert_eq!(mixed["folders"], json!([NESTED]));
    write(place.join("bank.py"), "balance = 2")?;
    let stale = agent.reply("docs_read", &json!({"folder":NESTED,"stale":true}))?;
    assert_eq!(stale["documents"][0]["id"], "fees");
    assert_eq!(stale["documents"][0]["changed"], json!(["bank.py"]));
    Ok(())
}

#[test]
fn folder_review_includes_nested_manifests_and_skips_ignored_files() -> Result<()> {
    let place = empty_repository("docs-exclusions")?;
    folders(&place)?;
    let mut agent = Agent::at(&place)?;
    let saved = agent.reply("docs_save", &folder_doc())?;
    let ignored = "apps/bank/generated/output.rs";
    write(place.join(ignored), "pub fn generated() {}")?;
    let page = agent.reply("docs_read", &json!({"path":ignored}))?;
    assert_eq!(page["documents"], json!([]));
    assert_eq!(agent.reply("docs_read", &json!({"id":"payments"}))?, saved);

    let nested = "apps/bank/fees/src/lib.rs";
    write(place.join(nested), "pub fn fee() {}")?;
    let page = agent.reply("docs_read", &json!({"path":nested,"stale":true}))?;
    assert_eq!(page["documents"][0]["id"], "payments");
    assert_eq!(page["documents"][0]["changed"], json!([BANK]));
    Ok(())
}

#[test]
fn folder_review_tracks_edits_deletions_and_new_visible_files() -> Result<()> {
    let place = empty_repository("docs-folder-live")?;
    folders(&place)?;
    let mut agent = Agent::at(&place)?;
    let mut args = folder_doc();
    let saved = agent.reply("docs_save", &args)?;
    let read = json!({"id":"payments"});
    write(place.join(LIB), SOURCE.replace('1', "2"))?;
    let edited = agent.reply("docs_read", &read)?;
    assert_eq!(edited["stale"], true);
    assert_eq!(edited["changed"], json!([BANK]));
    assert_ne!(edited["revision"], saved["revision"]);
    remove_file(place.join(LIB))?;
    let deleted = agent.reply("docs_read", &read)?;
    assert_eq!(deleted["stale"], true);
    assert_ne!(deleted["revision"], edited["revision"]);
    write(place.join(LIB), SOURCE)?;
    let reverted = agent.reply("docs_read", &read)?;
    assert_eq!(reverted["stale"], false);

    let added = "apps/bank/rates.csv";
    write(place.join(added), "rate\n2\n")?;
    let page = agent.reply("docs_read", &json!({"path":added,"stale":true}))?;
    assert_eq!(page["documents"][0]["id"], "payments");
    args["body"] = json!(format!("{PROCESS}Check rates against the ledger."));
    args["revision"].clone_from(&reverted["revision"]);
    agent.refused("docs_save", &args, "revision")?;
    let latest = agent.reply("docs_read", &read)?;
    assert_eq!(latest["changed"], json!([BANK]));
    args["revision"].clone_from(&latest["revision"]);
    let reviewed = agent.reply("docs_save", &args)?;
    assert_eq!(reviewed["stale"], false);
    remove_file(place.join(added))?;
    assert_eq!(agent.reply("docs_read", &read)?["stale"], true);
    Ok(())
}

#[test]
fn tracked_source_beside_local_storage_is_searchable_and_reviewable() -> Result<()> {
    let place = made("docs-database-neighbor")?;
    let file = ".stopslop/local_helpers.py";
    write(place.join(file), "def ledger_total(): return 1\n")?;
    let repo = git2::Repository::open(&place)?;
    let mut index = repo.index()?;
    index.add_path(Path::new(file))?;
    index.write()?;
    let mut agent = Agent::at(&place)?;
    let query = json!({"targets":[format!("{file}:1")]});
    let first = agent.reply("code_expand", &query)?;
    assert_eq!(item(&first, "selected")?["source"], "def ledger_total(): return 1");
    let mut input = note();
    input["files"] = json!([file]);
    agent.reply("docs_save", &input)?;
    write(place.join(file), "def ledger_total(): return 22\n")?;
    let after = agent.reply("code_expand", &query)?;
    assert_eq!(item(&after, "selected")?["source"], "def ledger_total(): return 22");
    let doc = agent.reply("docs_read", &json!({"id":"api/auth"}))?;
    assert_eq!(doc["changed"], json!([file]));
    Ok(())
}

#[test]
fn folder_review_skips_local_database_state_even_without_git_ignores() -> Result<()> {
    let place = made("docs-visible-state")?;
    write(place.join(".gitignore"), "")?;
    write(place.join(".stopslop/.gitignore"), "")?;
    write(place.join(".stopslop/local/stopslop.db.apply"), "")?;
    for draft in ["stopslop.db.proposal.53.tmp", "stopslop.spec.tmp", "stopslop.lock.tmp"] {
        write(place.join(".stopslop/local").join(draft), "draft")?;
    }
    let mut agent = Agent::at(&place)?;
    for file in [
        "stopslop.db",
        "stopslop.db-shm",
        "stopslop.db-wal",
        "stopslop.db-journal",
        "stopslop.db.apply",
        "stopslop.db.proposal.53.tmp",
        "stopslop.spec.tmp",
        "stopslop.lock.tmp",
    ] {
        let mut explicit = note();
        explicit["files"] = json!([format!(".stopslop/local/{file}")]);
        let (error, rejected) = agent.call("docs_save", &explicit)?;
        assert!(rejected, "{file}");
        let failure: Value = serde_json::from_str(&error)?;
        assert_eq!(failure["kind"], "invalid_argument");
        assert_eq!(failure["reason"], "internal_file");
    }
    let input = json!({"id":"review","template":"process","folders":["."],"body":PROCESS});
    agent.reply("docs_save", &input)?;
    write(place.join(".stopslop/local/stopslop.db.proposal.53.tmp"), "other")?;
    write(place.join(".stopslop/local/stopslop.spec.tmp"), "later")?;
    remove_file(place.join(".stopslop/local/stopslop.lock.tmp"))?;
    let read = json!({"id":"review"});
    assert_eq!(agent.reply("docs_read", &read)?["stale"], false);
    write(place.join(".stopslop/local_helpers.py"), "pass")?;
    // Root reviews exclude the project's own resources, including the review itself.
    assert_eq!(agent.reply("docs_read", &read)?["changed"], json!([]));
    write(place.join("local_helpers.py"), "pass")?;
    assert_eq!(agent.reply("docs_read", &read)?["changed"], json!(["."]));
    Ok(())
}

#[test]
fn a_broken_link_points_to_the_submitted_position() -> Result<()> {
    let place = made("docs-link-errors")?;
    let mut agent = Agent::at(&place)?;
    let mut input = json!({"id":"billing","template":"process","body":PROCESS});
    for (files, expected) in [
        (json!(["bank.py", "bank.py", "z.py", "a.py"]), "files[2]"),
        (json!(["bank.py", "../private", "a.py"]), "files[1]"),
        (json!(["bank.py", ".stopslop/local/stopslop.db"]), "files[1]"),
    ] {
        input["files"] = files;
        let (text, failed) = agent.call("docs_save", &input)?;
        assert!(failed && !text.contains("private"), "{text}");
        let error: Value = serde_json::from_str(&text)?;
        assert_eq!(error["details"]["fields"][0]["field"], expected, "{text}");
        if expected == "files[2]" {
            assert_eq!(error["reason"], "missing_file");
            assert_eq!(error["details"]["metadata"]["path"], "z.py");
        }
    }
    input["files"] = json!(["bank.py"]);
    input["folders"] = json!(["bank.py"]);
    let (text, failed) = agent.call("docs_save", &input)?;
    assert!(failed);
    assert_eq!(serde_json::from_str::<Value>(&text)?["reason"], "missing_folder");
    input["files"] = json!([]);
    input["folders"] = json!(["lost"]);
    let (text, failed) = agent.call("docs_save", &input)?;
    assert!(failed);
    let error: Value = serde_json::from_str(&text)?;
    assert_eq!(error["reason"], "missing_folder");
    assert_eq!(error["details"]["fields"][0]["field"], "folders");
    Ok(())
}

#[test]
fn relinking_a_deleted_file_still_requires_the_reviewed_revision() -> Result<()> {
    let place = made("docs-repair")?;
    let mut agent = Agent::at(&place)?;
    let mut input = note();
    let saved = agent.reply("docs_save", &input)?;
    remove_file(place.join("bank.py"))?;
    input["body"] = json!("Review transfers in the replacement.");
    input["files"] = json!(["new.py"]);
    let read = json!({"id":"api/auth"});
    let current = agent.reply("docs_read", &read)?;
    for (revision, reason) in
        [(&saved["revision"], "stale_revision"), (&current["revision"], "missing_file")]
    {
        input["revision"].clone_from(revision);
        let (text, failed) = agent.call("docs_save", &input)?;
        assert!(failed);
        assert_eq!(serde_json::from_str::<Value>(&text)?["reason"], reason);
        assert_eq!(agent.reply("docs_read", &read)?, current);
    }
    write(place.join("new.py"), "pass")?;
    let repaired = agent.reply("docs_save", &input)?;
    assert_eq!(repaired["files"], json!(["new.py"]));
    assert_eq!(repaired["stale"], false);
    Ok(())
}

#[test]
fn reordering_links_does_not_require_rewriting_the_document() -> Result<()> {
    let place = made("docs-order")?;
    write(place.join("a.py"), "pass")?;
    let mut agent = Agent::at(&place)?;
    let mut input = json!({"id":"build","template":"process","body":PROCESS,"files":["bank.py","a.py","bank.py"]});
    let first = agent.reply("docs_save", &input)?;
    assert_eq!(first["files"], json!(["a.py", "bank.py"]));
    input["revision"].clone_from(&first["revision"]);
    input["files"] = json!(["bank.py", "a.py"]);
    assert_eq!(agent.reply("docs_save", &input)?["files"], first["files"]);
    Ok(())
}
