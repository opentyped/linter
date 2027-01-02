//! A trusted harness claims work before handing an isolated stdio session to each delegate.
use super::{
    Agent, Client, checkout,
    contributions::{parallel, source, submission},
    handoff, made, only_group, task,
};
use anyhow::{Context as _, Result};
use serde_json::{Value, json};
use std::{fs, path::Path, process::Command};

fn offered(agent: &mut Client) -> Result<Vec<String>> {
    let list = agent.ask("tools/list", &json!({}))?;
    let mut names = Vec::new();
    for tool in list["tools"].as_array().context("missing tools")? {
        assert!(tool["inputSchema"]["properties"].get("directory").is_none());
        names.push(tool["name"].as_str().context("tool name")?.to_owned());
    }
    names.sort();
    Ok(names)
}

fn unclaimed(place: &Path, id: &Value) -> Result<()> {
    for anywhere in [false, true] {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_mcp"));
        cmd.arg("-C").arg(place).arg("--assignment").arg(id.as_str().context("id")?);
        if anywhere {
            cmd.arg("--anywhere");
        }
        let output = cmd.output()?;
        let reason = String::from_utf8(output.stderr)?;
        assert!(!output.status.success());
        assert!(reason.contains(if anywhere { "--anywhere" } else { "claim" }), "{reason}");
    }
    Ok(())
}

#[test]
fn readers_see_only_their_current_inputs_and_receipts() -> Result<()> {
    let place = made("limited-readers")?;
    let mut owner = Agent::at(&place)?;
    let output = json!({
        "count":{"type":"data","description":"Total.","schema":{"type":"integer"}},
        "risks":{"type":"data","description":"Counting risks.","schema":{"type":"string"},"optional":true}
    });
    owner.reply("catalog_save", &json!({"item":task("count/entries", &output)}))?;
    let run = owner.start_flow(&json!([{"name":"audit","groups":[
        {"name":"one","context":"blind","objective":"Count.","tasks":["count/entries"]},
        {"name":"two","context":"report","objective":"Check.",
         "tasks":["count/entries",{"task":"count/entries","as":"again"}]}
    ]}]))?;
    let groups = &run["stages"][0]["assignments"];
    let (a, b) = (&groups[0]["id"], &groups[1]["id"]);
    unclaimed(&place, a)?;
    owner.claim(a, "first")?;
    owner.claim(b, "second")?;
    for (id, other) in [(a, b), (b, a)] {
        let mut reader = Agent::assigned(&place, id)?;
        let mut client = Client::assigned(&place, id)?;
        assert_eq!(
            offered(&mut client)?,
            ["workflow_brief", "workflow_inputs", "workflow_output", "workflow_submit"]
        );
        let instructions = client.reply("workflow_brief", &json!({}))?;
        assert!(instructions.contains(id.as_str().context("id")?));
        assert!(!instructions.contains(other.as_str().context("id")?));
        client.refused("workflow_status", &json!({}), "unknown tool")?;
        let brief = reader.reply("workflow_brief", &json!({}))?;
        assert_eq!(brief["assignment"], *id);
        assert_eq!(brief["request"], "");
        assert_eq!(brief["inputs"], json!({}));
        assert!(!brief.to_string().contains(other.as_str().context("id")?));
        for name in [
            "code_search",
            "docs_read",
            "annotations_search",
            "catalog_read",
            "arch_rules",
            "workflow_claim",
            "workflow_status",
            "workflow_start",
            "workflow_consolidate",
            "workflow_diff",
            "ui_start",
            "workflow_approve",
            "workflow_apply",
        ] {
            reader.refused(name, &json!({}), "unknown tool")?;
        }
        reader.refused("workflow_brief", &json!({"directory":place}), "permission_denied")?;
        reader.refused("workflow_brief", &json!({"assignment":other}), "permission_denied")?;
        let block = json!({"assignment":other,"position":1,"blocked":"Pause."});
        reader.refused("workflow_submit", &block, "permission_denied")?;
        let submit = json!({"position":1,"outputs":{"count":5},"omitted":{"risks":"All counted."}});
        let reply = reader.reply("workflow_submit", &submit)?;
        assert_eq!(
            reply,
            json!({"assignment":id,"position":1,"verdict":"passed","complete":id==a})
        );
    }
    resume_report(&place, b, &mut owner)
}

fn resume_report(place: &Path, id: &Value, owner: &mut Agent) -> Result<()> {
    let mut client = Client::assigned(place, id)?;
    let mut report = Agent::assigned(place, id)?;
    let brief = report.reply("workflow_brief", &json!({}))?;
    assert_eq!(brief["position"], 2);
    let allowed = &brief["inputs"]["audit.two.count/entries.count"]["id"];
    let run = owner.reply("workflow_status", &json!({}))?;
    let first = &run["stages"][0]["assignments"][0];
    let sibling = &first["tasks"][0]["attempts"][0]["outputs"][0]["id"];
    assert_ne!(sibling, allowed);
    report.refused("workflow_output", &json!({"output":sibling}), "permission_denied")?;
    let page = report.reply("workflow_output", &json!({"output":allowed}))?;
    assert_eq!(page["text"], "5");
    let submit = json!({"assignment":id,"position":2,"outputs":{"count":5},
                        "omitted":{"risks":"Count confirmed."}});
    assert_eq!(report.reply("workflow_submit", &submit)?["complete"], true);
    assert!(offered(&mut client)?.is_empty());
    report.refused("workflow_output", &json!({"output":allowed}), "unknown tool")?;

    let lead = &run["stages"][0]["assignments"][2]["id"];
    let review = owner.claim(lead, "lead")?;
    assert_eq!(
        review["coordination"]["omitted"],
        json!({
            "one.count/entries.risks":"All counted.",
            "two.count/entries.risks":"All counted.",
            "two.again.risks":"Count confirmed."
        })
    );
    let reviews = json!({"one":"Five entries.","two":"Recount matches."});
    let done = owner.reply("workflow_consolidate", &handoff(lead, &reviews))?;
    assert_eq!(done["status"], "complete");
    Ok(())
}

#[test]
fn writer_capacity_is_shared_between_runs_without_blocking_readers() -> Result<()> {
    let place = made("writer-capacity")?;
    let mut owner = Agent::at(&place)?;
    let first = parallel(&mut owner)?;
    let writers = &first["stages"][0]["assignments"];
    let bank = &writers[0]["id"];
    let claim = owner.claim(bank, "bank")?;
    owner.claim(&writers[1]["id"], "fees")?;

    let second = owner.start_flow(&json!([{"name":"audit","groups":[
        {"name":"orders","objective":"Update orders.","tasks":["change/payment"],"scope":["orders.py"]},
        {"name":"tax","objective":"Update tax.","tasks":["change/payment"],"scope":["tax.py"]},
        {"name":"reader","objective":"Review requirements.","tasks":["describe/requirements"],"context":"report"}
    ]}]))?;
    let groups = &second["stages"][0]["assignments"];
    let tax = &groups[1]["id"];
    let mut lead = Client::at(&place)?;
    let run = json!({"run":second["id"]});
    let status = lead.reply("workflow_status", &run)?;
    for (group, state) in [("orders", "ready"), ("tax", "waiting"), ("reader", "ready")] {
        assert!(
            status.lines().any(|line| line.starts_with(state) && line.contains(group)),
            "{status}"
        );
    }
    owner.claim(&groups[0]["id"], "orders")?;
    owner.refused("workflow_claim", &json!({"assignment":tax,"agent":"tax"}), "writable")?;
    owner.claim(&groups[2]["id"], "reader")?;

    fs::write(checkout(&claim)?.join("bank.py"), "def pay(): return 42")?;
    owner.reply("workflow_submit", &submission(bank, "Correct payment."))?;
    let next = lead.reply("workflow_status", &run)?;
    assert!(next.lines().any(|line| line.starts_with("ready") && line.contains("tax")), "{next}");
    owner.claim(tax, "tax")?;
    Ok(())
}

#[test]
fn workers_and_coordinator_are_bound_to_their_own_checkouts() -> Result<()> {
    let place = made("limited-writers")?;
    let mut owner = Agent::at(&place)?;
    let run = parallel(&mut owner)?;
    let groups = &run["stages"][0]["assignments"];
    let (a, b, lead) = (&groups[0]["id"], &groups[1]["id"], &groups[2]["id"]);
    let bank = owner.claim(a, "bank")?;
    let fees = owner.claim(b, "fees")?;
    let mut writer = Agent::assigned(&place, a)?;
    let query = json!({"targets":["bank.py:1"]});
    let changed = "def transfer(): return 42";
    fs::write(checkout(&bank)?.join("bank.py"), changed)?;
    fs::write(checkout(&fees)?.join("fees.py"), "def fee(): return 1")?;
    assert_eq!(source(&mut writer, &query)?, changed);
    let args = json!({"assignment":b,"targets":["bank.py:1"]});
    writer.refused("code_expand", &args, "permission_denied")?;
    writer.refused("workflow_diff", &json!({"run":run["id"],"assignment":b}), "unknown tool")?;
    writer.refused("docs_read", &json!({"directory":place}), "permission_denied")?;
    let note = json!({"id":"bank","template":"note","files":["bank.py"],"body":"Transfer."});
    let saved = writer.reply("docs_save", &note)?;
    assert_eq!(saved["workflow_id"], run["id"]);
    assert!(checkout(&bank)?.join(".stopslop/documents/bank.md").is_file());
    owner.refused("docs_read", &json!({"id":"bank"}), "not_found")?;
    let attempt = submission(b, "Fee.");
    writer.refused("workflow_submit", &attempt, "permission_denied")?;
    owner.reply("workflow_submit", &attempt)?;
    writer.reply("workflow_submit", &submission(a, "Transfer."))?;
    writer.refused("code_expand", &query, "unknown tool")?;

    owner.claim(lead, "reviewer")?;
    let mut reviewer = Agent::assigned(&place, lead)?;
    let mut client = Client::assigned(&place, lead)?;
    let brief = reviewer.reply("workflow_brief", &json!({}))?;
    assert_eq!(brief["coordination"]["groups"], json!({"bank":a,"fees":b}));
    assert_eq!(source(&mut reviewer, &query)?, changed);
    inspect_groups(&mut reviewer, &brief)?;
    let submit = handoff(lead, &json!({"bank":"Transfer.","fees":"Fee."}));
    let receipt = reviewer.reply("workflow_consolidate", &submit)?;
    assert_eq!(receipt, json!({"assignment":lead,"position":1,"verdict":"passed","complete":true}));
    assert!(offered(&mut client)?.is_empty());
    assert_eq!(owner.reply("workflow_status", &json!({}))?["status"], "review");
    Ok(())
}

fn inspect_groups(agent: &mut Agent, brief: &Value) -> Result<()> {
    let run = &brief["run"];
    let bank = &brief["coordination"]["groups"]["bank"];
    let diff = agent.reply("workflow_diff", &json!({"run":run,"assignment":bank}))?;
    assert!(diff["text"].as_str().context("patch")?.contains("+def transfer"));
    let patch = &brief["inputs"]["fix.bank.change/payment.files"]["id"];
    assert_eq!(agent.reply("workflow_output", &json!({"output":patch}))?, diff);
    for args in [
        json!({"run":run}),
        json!({"run":run,"stage":1}),
        json!({"run":run,"assignment":brief["assignment"]}),
        json!({"run":run.as_i64().context("run")? + 1,"assignment":bank}),
    ] {
        agent.refused("workflow_diff", &args, "permission_denied")?;
    }
    Ok(())
}

#[test]
fn task_transitions_change_permissions_without_restarting_the_delegate() -> Result<()> {
    let place = made("changing-permissions")?;
    let mut owner = Agent::at(&place)?;
    let count = task(
        "audit/count",
        &json!({
            "count":{"type":"data","description":"Entry count.","schema":{"type":"integer"}}
        }),
    );
    let edit = task(
        "audit/edit",
        &json!({
            "patch":{"type":"patch","description":"Write the report."}
        }),
    );
    for item in [count, edit] {
        owner.reply("catalog_save", &json!({"item":item}))?;
    }
    let run = owner.start_flow(&json!([{"name":"audit","groups":[{
        "name":"calls","objective":"Audit payments.",
        "tasks":["audit/count","audit/edit",{"task":"audit/count","as":"verify"}]
    }]}]))?;
    let id = &only_group(&run["stages"][0])?["id"];
    let claim = owner.claim(id, "auditor")?;
    let mut agent = Agent::assigned(&place, id)?;
    let mut client = Client::assigned(&place, id)?;
    let note = json!({"id":"audit","template":"note","files":["bank.py"],"body":"One caller."});
    fs::write(place.join("bank.py"), "def other(): pass")?;
    let original = source(&mut agent, &json!({"targets":["bank.py:1"]}))?;
    assert!(original.contains("save(amount)"));
    assert_read_only(&mut client, &mut agent)?;
    let count = json!({"position":1,"outputs":{"count":1}});
    let receipt = client.reply("workflow_submit", &count)?;
    assert!(receipt.contains("passed") && receipt.contains("workflow_brief"), "{receipt}");
    assert!(offered(&mut client)?.iter().any(|entry| entry == "docs_save"));
    let saved = agent.reply("docs_save", &note)?;
    assert_eq!(saved["workflow_id"], run["id"]);
    assert!(checkout(&claim)?.join(".stopslop/documents/audit.md").is_file());
    let written = agent.reply("workflow_submit", &json!({"position":2}))?;
    assert_eq!(written["complete"], false);
    agent.refused("docs_save", &note, "unknown tool")?;
    assert_eq!(agent.reply("docs_read", &json!({"id":"audit"}))?, saved);
    let verified = agent.reply("workflow_submit", &json!({"position":3,"outputs":{"count":1}}))?;
    assert_eq!(verified["complete"], true);
    let finished = owner.reply("workflow_status", &json!({"run":run["id"]}))?;
    assert_eq!(finished["status"], "review");
    assert_eq!(finished["stages"][0]["snapshot"], only_group(&finished["stages"][0])?["snapshot"]);
    assert!(offered(&mut client)?.is_empty());
    assert!(!place.join(".stopslop/documents/audit.md").exists());
    Ok(())
}

fn assert_read_only(client: &mut Client, agent: &mut Agent) -> Result<()> {
    let names = offered(client)?;
    for name in ["docs_save", "catalog_delete", "annotations_save", "docs_templates_edit"] {
        assert!(!names.iter().any(|entry| entry == name));
        agent.refused(name, &json!({}), "unknown tool")?;
    }
    Ok(())
}
