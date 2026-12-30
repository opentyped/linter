//! Versioned documents and notes retain their provenance across workflow and database changes.
use super::{
    Agent,
    annotations::{READ, SAVE},
    made,
};
use anyhow::{Context as _, Result};
use serde_json::{Value, json};
use std::fs;

fn note() -> Value {
    json!({"id":"payments","template":"note","files":["bank.py"],"body":"Keep the retry key."})
}

fn annotation() -> Value {
    json!({"path":"bank.py","start_line":2,"group":"payments","note":"Check retry handling."})
}

#[test]
fn assigned_documents_and_notes_cannot_be_linked_to_another_run() -> Result<()> {
    let place = made("annotation-documents")?;
    let mut agent = Agent::at(&place)?;
    let other = agent.reply("workflow_start", &json!({"name":"design","request":"Review."}))?;
    let run = agent.start_flow(&json!([{"name":"edit","groups":[
        {"name":"links","objective":"Document retries.","tasks":["change/documentation","change/annotations"]}
    ]}]))?;
    let id = &run["stages"][0]["assignments"][0]["id"];
    agent.claim(id, "author")?;
    let filter = json!({"assignment":id,"workflow_id":run["id"]});
    for (write, read, key, mut draft) in
        [("docs_save", "docs_read", "documents", note()), (SAVE, READ, "annotations", annotation())]
    {
        draft["assignment"].clone_from(id);
        draft["workflow_id"].clone_from(&other["id"]);
        agent.refused(write, &draft, "workflow_id")?;
        assert_eq!(agent.reply(read, &filter)?[key], json!([]));
        draft.as_object_mut().context("input")?.remove("workflow_id");
        let saved = agent.reply(write, &draft)?;
        assert_eq!(saved["workflow_id"], run["id"]);
        draft["id"].clone_from(&saved["id"]);
        draft["revision"].clone_from(&saved["revision"]);
        draft["workflow_id"].clone_from(&other["id"]);
        draft[if write == SAVE { "note" } else { "body" }] = json!("Replace the retry key.");
        agent.refused(write, &draft, "workflow_id")?;
        let exact = json!({"assignment":id,"id":saved["id"]});
        assert_eq!(agent.reply(read, &exact)?, saved);
        assert_eq!(agent.reply(read, &filter)?[key][0]["id"], saved["id"]);
        assert_eq!(agent.reply(read, &json!({}))?[key], json!([]));
    }
    Ok(())
}

#[test]
fn authored_files_and_historical_links_survive_a_fresh_local_database() -> Result<()> {
    let place = made("superseded-documents")?;
    let mut agent = Agent::at(&place)?;
    let mut guide = note();
    guide["id"] = json!("workflows/1");
    let original = agent.reply("docs_save", &guide)?;
    let run = agent.reply("workflow_start", &json!({"name":"docs","request":"Review retries."}))?;
    let mut doc = note();
    doc["workflow_id"].clone_from(&run["id"]);
    let saved = agent.reply("docs_save", &doc)?;
    let mut draft = annotation();
    draft["workflow_id"].clone_from(&run["id"]);
    let linked = agent.reply(SAVE, &draft)?;
    let assignment = &run["stages"][0]["assignments"][0]["id"];
    let brief = agent.claim(assignment, "reader")?;
    let block =
        json!({"assignment":assignment,"position":brief["position"],"blocked":"Scope changed."});
    agent.reply("workflow_submit", &block)?;
    let restart = json!({"name":"docs","previous_run":run["id"],"request":"Review transfers."});
    let fresh = agent.reply("workflow_start", &restart)?;
    assert_eq!(fresh["previous_run"], run["id"]);
    assert_eq!(agent.reply("workflow_status", &json!({"run":run["id"]}))?["status"], "superseded");
    drop(agent);
    fs::remove_dir_all(place.join(".stopslop/local"))?;

    let mut agent = Agent::at(&place)?;
    agent.refused("workflow_status", &json!({"run":run["id"]}), "not_found")?;
    let filter = json!({"workflow_id":run["id"]});
    assert_eq!(agent.reply("docs_read", &filter)?["documents"][0]["id"], saved["id"]);
    assert_eq!(agent.reply(READ, &filter)?, json!({"annotations":[linked]}));
    let read = json!({"id":"workflows/1"});
    assert_eq!(agent.reply("docs_read", &read)?, original);
    guide["workflow_id"].clone_from(&run["id"]);
    guide["revision"].clone_from(&original["revision"]);
    agent.refused("docs_save", &guide, "not_found")?;
    assert_eq!(agent.reply("docs_read", &read)?, original);
    agent.refused(SAVE, &draft, "not_found")?;
    for (tool, mut input, prior, field) in
        [("docs_save", doc, saved, "body"), (SAVE, draft, linked, "note")]
    {
        input["id"].clone_from(&prior["id"]);
        input["revision"].clone_from(&prior["revision"]);
        input[field] = json!("Reuse the same key on retry.");
        let edited = agent.reply(tool, &input)?;
        assert_eq!(edited["workflow_id"], run["id"]);
        assert_eq!(edited[field], input[field]);
    }
    Ok(())
}

fn audit(agent: &mut Agent, stage: &Value, document: &Value) -> Result<Value> {
    let group = &stage["assignments"][0];
    let id = &group["id"];
    let brief = agent.claim(id, "reader")?;
    assert_eq!(brief["task"]["id"], "evaluate/documentation");
    let read = json!({"assignment":id,"id":document["id"]});
    assert_eq!(agent.reply("docs_read", &read)?, *document);
    let mut edit = note();
    edit["assignment"].clone_from(id);
    agent.refused("docs_save", &edit, "read-only")?;
    let append = json!({"assignment":id,"id":document["id"],"body":"Replace the key."});
    agent.refused("docs_append", &append, "read-only")?;
    let mut submit = json!({"assignment":id,"position":brief["position"],
                            "outputs":{"audit":brief["task"]["example"]}});
    agent.refused("workflow_submit", &submit, "audit")?;
    submit["outputs"]["audit"] = json!({"documents":[{
        "id":document["id"], "revision":document["revision"], "words":document["words"],
        "disposition":"Keep retry instructions.", "changes":[], "risks":[],
        "guarantees":["Reuse the original key."]
    }],"changes":[]});
    agent.reply("workflow_submit", &submit)?;
    let reviews =
        json!({(group["name"].as_str().context("group")?):"Verified the retry guarantee."});
    agent.finish_stage(stage, &reviews)
}

#[test]
fn docs_plan_stops_before_editing_and_full_review_keeps_source_links() -> Result<()> {
    let place = made("docs-review")?;
    let mut agent = Agent::at(&place)?;
    let mut procedure = json!({"id":"retry","template":"process","files":["bank.py"],
        "body":"# Payment\n\n## Steps\nIt is important to reuse the key.\n\n## Checks\nVerify the key."});
    let original = agent.reply("docs_save", &procedure)?;
    let mut request = json!({"name":"docs","mode":"plan","request":"Review payment retries."});
    let plan = agent.reply("workflow_start", &request)?;
    let done = audit(&mut agent, &plan["stages"][0], &original)?;
    assert_eq!(done["status"], "complete");
    assert_eq!(done["stages"][0]["snapshot"], plan["baseline"]);

    request["mode"] = json!("full");
    let full = agent.reply("workflow_start", &request)?;
    let edit = audit(&mut agent, &full["stages"][0], &original)?;
    let stage = &edit["stages"][1];
    let writer = &stage["assignments"][0]["id"];
    let brief = agent.claim(writer, "writer")?;
    assert_eq!(brief["task"]["id"], "change/documentation");
    procedure["assignment"].clone_from(writer);
    procedure["revision"].clone_from(&original["revision"]);
    procedure["workflow_id"].clone_from(&full["id"]);
    procedure["body"] =
        json!("# Payment\n\n## Steps\nReuse the key.\n\n## Checks\nVerify the key.");
    let saved = agent.reply("docs_save", &procedure)?;
    assert_eq!(saved["workflow_id"], full["id"]);
    assert_eq!(saved["files"], original["files"]);
    let submit = json!({"assignment":writer,"position":brief["position"],
        "outputs":{"revisions":{"documents":[{
            "id":"retry","revision":saved["revision"],"before":original["words"],"after":saved["words"],
            "disposition":"Cut introduction.","usage":[],"checks":["Same source and guarantee."]
        }],"blocked":[]}}
    });
    agent.reply("workflow_submit", &submit)?;
    let verify = agent.finish_stage(stage, &json!({"documents":"Checked source links."}))?;
    let finished = audit(&mut agent, &verify["stages"][2], &saved)?;
    assert_eq!(finished["status"], "review");
    assert_eq!(agent.reply("docs_read", &json!({"id":"retry"}))?, original);
    Ok(())
}
