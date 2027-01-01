//! Parallel work over independent sessions, from claim to the owner's review.
use super::{Agent, checkout, handoff, item, made, task};
use anyhow::{Context as _, Result};
use serde_json::{Value, json};
use std::{fs, path::Path, sync::Barrier, thread};

pub(super) fn parallel(agent: &mut Agent) -> Result<Value> {
    let outputs = json!({
        "files":{"type":"patch","description":"Corrected payment files."},
        "reason":{"type":"data","description":"Reason for change.",
                  "schema":{"type":"string","minLength":1}}
    });
    let patch = task("change/payment", &outputs);
    agent.reply("catalog_save", &json!({"item":patch}))?;
    agent.start_flow(&json!([{"name":"fix","groups":[
        {"name":"bank","objective":"Update pay.","tasks":["change/payment"],
         "scope":["bank.py",".stopslop/documents/**"]},
        {"name":"fees","objective":"Create a fee schedule.","tasks":["change/payment"],
         "scope":["fees.py"]}
    ]}]))
}

pub(super) fn submission(id: &Value, reason: &str) -> Value {
    json!({"assignment":id,"position":1,"outputs":{"reason":reason}})
}

pub(super) fn source(agent: &mut Agent, args: &Value) -> Result<String> {
    let page = agent.reply("code_expand", args)?;
    Ok(item(&page, "selected")?["source"].as_str().context("missing source")?.to_owned())
}

#[test]
fn assignments_isolate_reads_and_writes_until_coordinator_review() -> Result<()> {
    let place = made("out-of-order")?;
    let original = fs::read_to_string(place.join("bank.py"))?;
    let mut agent = Agent::at(&place)?;
    let run = parallel(&mut agent)?;
    let groups = &run["stages"][0]["assignments"];
    let (a, b, lead) = (&groups[0]["id"], &groups[1]["id"], &groups[2]["id"]);
    let query = |id: &Value| json!({"assignment":id,"targets":["bank.py:1"]});
    agent.refused("code_expand", &query(a), "claim")?;
    let left = agent.claim(a, "author")?;
    agent.refused("workflow_claim", &json!({"assignment":b,"agent":"author"}), "separate")?;
    let right = agent.claim(b, "editor")?;
    let bank = checkout(&left)?;
    let fees = checkout(&right)?;
    assert_ne!(bank, fees);
    for root in [bank, fees] {
        assert!(root.starts_with(place.join(".stopslop/local/worktrees")));
        assert!(root.join(".git").is_file());
    }
    edit_checkouts(&mut agent, &place, &left, &right)?;
    let mut anywhere = Agent::anywhere()?;
    anywhere.refused("code_expand", &query(a), "workflow_brief")?;
    let locate = json!({"directory":place,"assignment":a});
    assert_eq!(anywhere.reply("workflow_brief", &locate)?, left);
    anywhere.refused("docs_read", &locate, "either")?;
    assert_eq!(source(&mut anywhere, &query(a))?, REPLACEMENT);
    let append = json!({"assignment":a,"id":"transfer","body":"No fee included."});
    anywhere.reply("docs_append", &append)?;
    let read = json!({"assignment":a,"id":"transfer"});
    let updated = agent.reply("docs_read", &read)?;
    assert!(updated["body"].as_str().is_some_and(|s| s.contains("No fee included.")));

    let second = submission(b, "Added fee schedule.");
    agent.reply("workflow_submit", &second)?;
    assert!(!fees.exists());
    agent.refused("workflow_submit", &second, "claim")?;
    agent.refused("workflow_claim", &json!({"assignment":lead,"agent":"lead"}), "not ready")?;
    let first = submission(a, "Changed transfer.");
    let mut fake = first.clone();
    fake["outputs"]["files"] = json!("pretend.patch");
    agent.refused("workflow_submit", &fake, "Git supplies")?;
    fs::write(bank.join("fees.py"), "unrelated")?;
    agent.refused("workflow_submit", &first, "outside the scope")?;
    fs::remove_file(bank.join("fees.py"))?;
    agent.reply("workflow_submit", &first)?;
    assert!(!bank.exists());
    anywhere.refused("docs_read", &read, "claim")?;
    anywhere.refused("docs_append", &append, "claim")?;
    verify_integration(&mut agent, &run, &updated)?;
    assert_eq!(fs::read_to_string(place.join("bank.py"))?, original);
    assert!(!place.join("fees.py").exists() && !place.join(DOC).exists());
    Ok(())
}

const REPLACEMENT: &str = "def transfer(): return 42";
const DOC: &str = ".stopslop/documents/transfer.md";

fn edit_checkouts(agent: &mut Agent, place: &Path, left: &Value, right: &Value) -> Result<()> {
    let bank = checkout(left)?;
    let fees = checkout(right)?;
    let query = |id: &Value| json!({"assignment":id,"targets":["bank.py:1"]});
    fs::write(bank.join("bank.py"), REPLACEMENT)?;
    fs::write(fees.join("fees.py"), "def fee(): return 1")?;
    let root = json!({"targets":["bank.py:1"]});
    let before = source(agent, &root)?;
    assert!(before.contains("save(amount)"));
    assert_eq!(source(agent, &query(&left["assignment"]))?, REPLACEMENT);
    assert_eq!(source(agent, &query(&right["assignment"]))?, before);
    assert_eq!(source(agent, &root)?, before);
    let note = json!({"assignment":left["assignment"],"id":"transfer","template":"note",
                      "files":["bank.py"],"body":"Transfer returns 42."});
    let saved = agent.reply("docs_save", &note)?;
    assert_eq!(saved["workflow_id"], left["run"]);
    assert!(bank.join(DOC).is_file() && !fees.join(DOC).exists() && !place.join(DOC).exists());
    let sibling = json!({"assignment":right["assignment"],"id":"transfer"});
    for args in [sibling, json!({"id":"transfer"})] {
        agent.refused("docs_read", &args, "not_found")?;
    }
    Ok(())
}

fn verify_integration(agent: &mut Agent, run: &Value, updated: &Value) -> Result<()> {
    let groups = &run["stages"][0]["assignments"];
    let a = &groups[0]["id"];
    let lead = &groups[2]["id"];
    let review = agent.claim(lead, "lead")?;
    assert_eq!(source(agent, &json!({"assignment":lead,"targets":["bank.py:1"]}))?, REPLACEMENT);
    assert_eq!(fs::read_to_string(checkout(&review)?.join("fees.py"))?, "def fee(): return 1");
    assert_eq!(agent.reply("docs_read", &json!({"assignment":lead,"id":"transfer"}))?, *updated);
    let diff = agent.reply("workflow_diff", &json!({"run":run["id"],"assignment":a}))?;
    let patch = diff["text"].as_str().context("missing diff")?;
    assert!(patch.contains("+def transfer") && patch.contains(DOC) && !patch.contains("fees.py"));
    let output = &review["inputs"]["fix.bank.change/payment.files"]["id"];
    assert_eq!(agent.reply("workflow_output", &json!({"output":output}))?, diff);
    let partial = handoff(lead, &json!({"bank":"Reviewed transfer."}));
    agent.refused("workflow_consolidate", &partial, "every group")?;
    let mut all = handoff(lead, &json!({"bank":"Verified transfer.","fees":"Verified fee."}));
    all["handoff"]["action"] = json!(" ");
    agent.refused("workflow_consolidate", &all, "action")?;
    all["handoff"]["action"] = json!("Verified both files together.");
    let finished = agent.reply("workflow_consolidate", &all)?;
    assert_eq!(finished["status"], "review");
    assert!(!checkout(&review)?.exists());
    let summary =
        agent.reply("workflow_diff", &json!({"run":run["id"],"stage":1,"summary":true}))?;
    let files = summary["text"].as_str().context("missing summary")?;
    assert!(files.contains("bank.py") && files.contains("fees.py") && files.contains(DOC));
    assert!(!files.contains(".stopslop/local"));
    let apply = json!({"run":run["id"],"snapshot":finished["stages"][0]["snapshot"]});
    agent.refused("workflow_apply", &apply, "unknown tool workflow_apply")?;
    assert_eq!(agent.reply("workflow_status", &json!({"run":run["id"]}))?, finished);
    Ok(())
}

#[test]
fn concurrent_submissions_reload_once_in_task_order() -> Result<()> {
    let place = made("concurrent-submissions")?;
    let mut first = Agent::at(&place)?;
    let mut second = Agent::at(&place)?;
    let run = parallel(&mut first)?;
    let groups = &run["stages"][0]["assignments"];
    let left = first.claim(&groups[0]["id"], "one")?;
    let right = second.claim(&groups[1]["id"], "two")?;
    fs::write(checkout(&left)?.join("bank.py"), "amount = 2")?;
    fs::write(checkout(&right)?.join("fees.py"), "fee = 1")?;
    let reason = "Check π units. ".repeat(600);
    let bank = submission(&left["assignment"], &reason);
    let fees = submission(&right["assignment"], "One unit.");
    let start = Barrier::new(2);
    thread::scope(|scope| {
        let writer = scope.spawn(|| {
            start.wait();
            first.reply("workflow_submit", &bank)
        });
        start.wait();
        second.reply("workflow_submit", &fees)?;
        writer.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic))
    })?;
    drop((first, second));
    let mut fresh = Agent::at(&place)?;
    let progress = fresh.reply("workflow_status", &json!({"run":run["id"]}))?;
    let results = &progress["stages"][0]["assignments"];
    assert_eq!(progress["stages"][0]["status"], "active");
    assert_eq!(results[2]["role"], "coordinator");
    assert_eq!(results[2]["status"], "ready");
    for (index, expected) in [bank, fees].iter().enumerate() {
        let result = &results[index];
        assert_eq!(result["id"], expected["assignment"]);
        assert_eq!(result["status"], "complete");
        let attempts = result["tasks"][0]["attempts"].as_array().context("attempts")?;
        assert_eq!(attempts.len(), 1);
        assert_eq!(attempts[0]["verdict"], "passed");
        let outputs = attempts[0]["outputs"].as_array().context("outputs")?;
        let data = outputs.iter().find(|o| o["name"] == "reason").context("reason")?;
        let mut args = json!({"output":data["id"],"limit":1023});
        let mut body = String::new();
        loop {
            let page = fresh.reply("workflow_output", &args)?;
            let chunk = page["text"].as_str().context("text")?;
            assert!(!chunk.is_empty() && chunk.len() <= 1023);
            body.push_str(chunk);
            if page["next"].is_null() {
                break;
            }
            assert_eq!(page["next"], body.len());
            args["offset"].clone_from(&page["next"]);
        }
        assert_eq!(serde_json::from_str::<Value>(&body)?, expected["outputs"]["reason"]);
    }
    let lead = &results[2]["id"];
    let review = fresh.claim(lead, "lead")?;
    let steps = review["instruction"].as_str().context("missing instruction")?;
    assert!(steps.contains("workflow_diff") && steps.contains("workflow_consolidate"), "{steps}");
    let reviews = json!({"bank":"Two units.","fees":"One unit."});
    let done = fresh.reply("workflow_consolidate", &handoff(lead, &reviews))?;
    assert_eq!(done["status"], "review");
    Ok(())
}
