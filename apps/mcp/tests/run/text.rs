//! Follow the handles and instructions visible to an agent, using real stdio calls.
use super::{Agent, Client, docs::GOAL, made, task};
use anyhow::{Context as _, Result};
use serde_json::json;

fn after<'a>(text: &'a str, marker: &str) -> Result<&'a str> {
    text.split_once(marker)
        .and_then(|(_, tail)| tail.split_whitespace().next())
        .with_context(|| format!("missing {marker} in {text}"))
}

#[test]
fn the_next_agent_sees_one_stage_and_can_look_up_earlier_published_results() -> Result<()> {
    let place = made("forward-stage")?;
    let mut lead = Agent::at(&place)?;
    let policy = json!({"id":"prices/boundary","body":"Apply the discount from the tenth item."});
    let terms = task(
        "price/offer",
        &json!({
            "rate":{"type":"data","description":"Published offer.","schema":{"type":"string"}},
            "private":{"type":"data","description":"Internal receipt.","schema":{"type":"string"}}
        }),
    );
    let mut calculation = task(
        "price/check",
        &json!({
            "total":{"type":"data","description":"Cents.","schema":{"type":"integer"}}
        }),
    );
    calculation["skills"] = json!(["prices/boundary"]);
    for item in [policy, terms, calculation] {
        lead.reply("catalog_save", &json!({"item": item}))?;
    }
    let run = lead.start_flow(&json!([
        {"name":"terms","groups":[{"name":"offer","objective":"Publish the terms.","context":"report",
          "tasks":["price/offer"],"publish":["price/offer.rate"]}]},
        {"name":"price","groups":[{"name":"ten","objective":"Calculate the total.","context":"report","tasks":["price/check"]}]},
        {"name":"audit","groups":[{"name":"check","objective":"Verify the total.","context":"report","tasks":["price/check"]}]}
    ]))?;
    let first = &super::only_group(&run["stages"][0])?["id"];
    lead.claim(first, "terms")?;
    let rate = "unprinted 🧩\n".repeat(800);
    let next = lead.reply(
        "workflow_submit",
        &json!({"assignment":first,"position":1,
        "outputs":{"rate":rate,"private":"Confidential receipt"}}),
    )?;
    let original = &next["stages"][0]["assignments"][0]["tasks"][0]["attempts"][0]["outputs"];
    let result_id = |name| -> Result<i64> {
        original
            .as_array()
            .context("results")?
            .iter()
            .find(|r| r["name"] == name)
            .and_then(|r| r["id"].as_i64())
            .context("missing result")
    };
    let second = &super::only_group(&next["stages"][1])?["id"];
    let middle = lead.claim(second, "calculator")?;
    assert_eq!(middle["inputs"]["terms.offer.price/offer.rate"]["id"], result_id("rate")?);
    assert_eq!(middle["inputs"].as_object().context("inputs")?.len(), 1);
    let next = lead.reply(
        "workflow_submit",
        &json!({"assignment":second,"position":1,"outputs":{"total":1800}}),
    )?;
    let third = &super::only_group(&next["stages"][2])?["id"];
    let mut manager = Client::at(&place)?;
    let brief = manager.reply("workflow_claim", &json!({"assignment":third,"agent":"auditor"}))?;
    assert!(
        brief.contains("price / ten") && brief.contains("outputs={total: <integer>}"),
        "{brief}"
    );
    assert!(brief.contains("workflow_inputs") && brief.contains("prices/boundary"));
    for excluded in ["terms / offer", "unprinted", "Confidential", "tenth item", "Trace pay"] {
        assert!(!brief.contains(excluded), "{brief}");
    }
    let mut delegate = Client::assigned(&place, third)?;
    assert_eq!(delegate.reply("workflow_brief", &json!({}))?, brief);
    check_optional_material(&mut delegate)?;
    let found = delegate.reply("workflow_inputs", &json!({"query":"TeRms"}))?;
    assert!(found.contains(&format!("#{} · terms / offer", result_id("rate")?)), "{found}");
    assert!(!found.contains("private") && !found.contains("unprinted"));
    delegate.refused(
        "workflow_inputs",
        &json!({"assignment":second}),
        "outside the claimed assignment",
    )?;
    delegate.refused(
        "workflow_output",
        &json!({"output":result_id("private")?}),
        "outside the claimed assignment",
    )?;
    verify_output_pages(&mut delegate, result_id("rate")?, &rate)?;
    let done =
        delegate.reply("workflow_submit", &json!({"position":1,"outputs":{"total":1800}}))?;
    assert!(done.contains("complete"));
    let status = manager.reply("workflow_status", &json!({"run":run["id"]}))?;
    assert!(status.contains("complete") && !status.contains("terms / offer"));
    Ok(())
}

fn verify_output_pages(delegate: &mut Client, id: i64, expected: &str) -> Result<()> {
    let mut assembled = String::new();
    loop {
        let reply =
            delegate.reply("workflow_output", &json!({"output":id, "offset":assembled.len()}))?;
        let Some((text, next)) = reply.rsplit_once("\nMore results — repeat with offset=") else {
            assembled.push_str(&reply);
            break;
        };
        assert!(!text.is_empty() && text.len() <= 4096);
        assembled.push_str(text);
        assert_eq!(next, format!("{}.", assembled.len()));
    }
    assert_eq!(assembled, expected);
    Ok(())
}

fn check_optional_material(delegate: &mut Client) -> Result<()> {
    let example = delegate.reply("workflow_brief", &json!({"example":true}))?;
    assert!(example.contains("Trace pay") && !example.contains("workflow_submit"));
    let lesson = delegate.reply("workflow_brief", &json!({"skill":"prices/boundary"}))?;
    assert_eq!(lesson, "Apply the discount from the tenth item.");
    delegate.refused("workflow_brief", &json!({"skill":"preload/main"}), "choose a skill")?;
    Ok(())
}

#[test]
fn built_in_stage_previews_keep_every_task_readable() -> Result<()> {
    let project = workflow::Project::open(&made("task-sizes")?)?;
    let catalog = project.library().catalog()?;
    let mut seen = 0;
    let mut longest = (0, 0, String::new());
    for flow in &catalog.workflows {
        for stage in &flow.stages {
            let preview = workflow::StagePreview::preview(&catalog, flow, &stage.name, "full")?;
            for entry in preview.assignments {
                let brief = json!({"assignment":"1234567890123456", "position":entry.position,
                    "run":999, "stage":stage.name, "task":entry.task, "skills":entry.lessons,
                    "objective":entry.objective});
                let text = toolbox::reply::instructions(&brief);
                assert!(
                    text.starts_with("# ")
                        && text.contains("## Steps")
                        && text.contains("## Done when")
                );
                assert!(!text.contains("additionalProperties") && !text.contains("null ·"));
                for lesson in &entry.lessons {
                    assert!(text.contains(&lesson.id), "{}", lesson.id);
                    assert_eq!(text.contains(lesson.body.trim()), lesson.preload, "{}", lesson.id);
                }
                let lines = text.lines().count();
                assert!(
                    lines <= 100 && text.len() <= 8192,
                    "{} has {lines} lines and {} bytes",
                    entry.task.id,
                    text.len()
                );
                seen += 1;
                longest = longest.max((lines, text.len(), entry.task.id));
            }
        }
    }
    assert!(seen > 0);
    eprintln!(
        "{} workflows, {seen} task occurrences. Longest by lines {longest:?}",
        catalog.workflows.len()
    );
    Ok(())
}

fn revision(text: &str) -> Result<&str> {
    after(text, "Revision: ")
}

#[test]
fn navigation_preserves_source_locations_and_architecture_findings() -> Result<()> {
    let place = made("text-navigation")?;
    super::dependencies::lock(&place)?;
    let mut client = Client::at(&place)?;
    let hits = client.reply("code_search", &json!({"query":"save"}))?;
    assert!(hits.contains("bank.py:1") && hits.contains("save(amount)"), "{hits}");
    let query = json!({"targets":["bank.py:1"]});
    let source = client.reply("code_expand", &query)?;
    assert!(source.contains("bank.py:1\ndef save(amount):\n    return amount"), "{source}");
    assert!(source.contains("Source revision: ") && source.contains("pay()"), "{source}");
    let impact = client.reply("code_impact", &query)?;
    assert!(impact.contains("Used by") && impact.contains("bank.py:5"), "{impact}");
    let file = client.reply("code_outline", &json!({"targets":["bank.py"]}))?;
    assert!(file.contains("save(amount)") && !file.contains("return amount"), "{file}");
    let placement = client.reply("arch_overview", &json!({"path":"low/a.py"}))?;
    assert!(placement.contains("in low [std]"));
    let dependencies = client.reply("arch_dependencies", &json!({}))?;
    assert!(dependencies.contains("Dependency findings"), "{dependencies}");
    let rules = client.reply("arch_rules", &json!({"names":["allow"]}))?;
    assert!(rules.contains("stopslop:allow-file"));
    let findings = client.reply("arch_check", &json!({}))?;
    assert!(findings.lines().next().is_some_and(|s| s.contains("findings")), "{findings}");
    assert!(
        findings.contains(".stopslop/stopslop.spec:2") && findings.contains("low"),
        "{findings}"
    );
    Ok(())
}

#[test]
fn skill_search_is_a_list_and_read_keeps_the_instructions() -> Result<()> {
    let mut client = Client::at(&made("text-skills")?)?;
    let main = client.reply("catalog_read", &json!({"kind":"skill", "id":"preload/main"}))?;
    assert!(main.contains("code_search") && main.contains("code_expand"));
    assert!(main.contains("fresh context") && main.contains("without repository access"));
    let id = "ledger/review";
    let body =
        "# Reconcile transfers\n\nCompare each receipt against the ledger.\n\nKeep both rows.";
    let skill = json!({"id":id,"body":body,"tags":["database"]});
    assert_eq!(client.reply("catalog_save", &json!({"item":skill}))?, "Saved ledger/review");
    let hits = client.reply("catalog_search", &json!({"tag":"database"}))?;
    assert!(hits.contains(id) && hits.contains("Reconcile transfers"), "{hits}");
    assert!(!hits.contains("Keep both rows.") && !hits.contains("ranking"));
    let key = json!({"kind":"skill","id":id});
    let full = client.reply("catalog_read", &key)?;
    assert!(full.contains(body) && full.contains("database"), "{full}");
    assert_eq!(full.matches("Reconcile transfers").count(), 1);
    let menu = client.reply("catalog_read", &json!({"kind":"workflow"}))?;
    assert!(menu.contains("refactor") && !menu.contains("## 1."), "{menu}");
    assert!(client.reply("catalog_delete", &key)?.contains(id));
    client.refused("catalog_read", &key, "Not found")
}

#[test]
fn document_edits_return_a_fresh_revision_without_echoing_the_body() -> Result<()> {
    let place = made("text-docs")?;
    let mut client = Client::at(&place)?;
    let document =
        json!({"id":"ledger","template":"note","files":["bank.py"],"body":"Reconcile silverwire."});
    let saved = client.reply("docs_save", &document)?;
    assert!(!saved.contains("silverwire") && saved.contains("Words: 2"), "{saved}");
    let appended =
        client.reply("docs_append", &json!({"id":"ledger","body":"Check transfer fees."}))?;
    assert_ne!(revision(&saved)?, revision(&appended)?);
    let menu = client.reply("docs_read", &json!({}))?;
    assert!(menu.contains("ledger") && !menu.contains("Revision:") && !menu.contains(".stopslop"));
    let read = client.reply("docs_read", &json!({"id":"ledger"}))?;
    assert_eq!(revision(&read)?, revision(&appended)?);
    assert!(read.contains("Words: 5"), "{read}");
    assert!(read.contains("bank.py") && read.contains("Check transfer fees."), "{read}");
    let results = client.reply("docs_search", &json!({"query":"silverwire"}))?;
    assert!(results.contains("ledger") && results.contains("silverwire"), "{results}");
    let item = json!({"id":"memo","description":"Short memo.","starter":"# Memo\n"});
    let created = client.reply("docs_templates_create", &item)?;
    assert!(created.contains("memo") && !created.contains("# Memo"));
    let key = json!({"id":"memo","compare":true});
    let comparison = client.reply("docs_templates_read", &key)?;
    assert!(comparison.contains("# Memo"), "{comparison}");
    let mut template = Agent::at(&place)?.reply("docs_templates_read", &json!({"id":"memo"}))?;
    template["description"] = json!("Shorter memo.");
    let input = json!({"template":template,"revision":revision(&comparison)?});
    let updated = client.reply("docs_templates_edit", &input)?;
    let delete = json!({"id":"memo","revision":revision(&updated)?});
    assert!(client.reply("docs_templates_delete", &delete)?.contains("memo"));
    Ok(())
}

#[test]
fn annotations_keep_the_target_and_only_expose_edit_tokens_on_demand() -> Result<()> {
    let mut client = Client::at(&made("text-notes")?)?;
    let input =
        json!({"path":"bank.py","start_line":1,"group":"review","note":"Inspect silverwire."});
    let saved = client.reply("annotations_save", &input)?;
    let id = after(&saved, "annotation ")?.parse::<i64>()?;
    let found = client.reply("annotations_search", &json!({"query":"silverwire"}))?;
    assert!(found.contains(&id.to_string()) && found.contains("bank.py:1"), "{found}");
    assert!(found.contains("silverwire") && !found.contains("Revision:"), "{found}");
    let read = client.reply("annotations_read", &json!({"id":id}))?;
    assert_eq!(revision(&read)?, revision(&saved)?);
    let delete = json!({"id":id,"revision":revision(&read)?});
    assert!(client.reply("annotations_delete", &delete)?.contains(&id.to_string()));
    Ok(())
}

#[test]
fn assignments_can_be_completed_using_only_the_text_replies() -> Result<()> {
    let mut client = Client::at(&made("text-workflow")?)?;
    let output = json!({"review":{"type":"data","description":"Findings.",
        "schema":{"type":"object","properties":{"count":{"type":"integer","minimum":1}},
                  "required":["count"],"additionalProperties":false}}});
    let item = task("audit/amount", &output);
    client.reply("catalog_save", &json!({"item":item}))?;
    let plan = json!({"id":"audit","description":"Review payments.",
        "stages":[{"name":"audit","groups":[{"name":"bank","objective":"Count transfers.",
                  "context":"report","tasks":["audit/amount"]}]}]});
    client.reply("catalog_save", &json!({"item":plan}))?;
    let started = client.reply("workflow_start", &json!({"name":"audit","request":"Count."}))?;
    assert!(!started.contains("baseline") && !started.contains("coordinator"), "{started}");
    let run = after(&started, "Run ")?.parse::<i64>()?;
    let id = after(&started, "ready · assignment ")?;
    let claim = json!({"assignment":id,"agent":"analyst"});
    let brief = client.reply("workflow_claim", &claim)?;
    assert!(brief.contains("Trace each call") && brief.contains("minimum=1"), "{brief}");
    assert!(brief.contains("required: count") && brief.contains("no extra fields"));
    let position = after(&brief, "position ")?.parse::<usize>()?;
    let status_input = json!({"run":run});
    let pause = json!({"assignment":id,"position":position,"blocked":"Check the settlement date."});
    let paused = client.reply("workflow_submit", &pause)?;
    assert!(paused.contains("Check the settlement date."), "{paused}");
    let status = client.reply("workflow_status", &status_input)?;
    assert!(
        status.contains("blocked · assignment") && status.contains("Check the settlement date."),
        "{status}"
    );
    assert_eq!(status.matches("Resolve the blocker").count(), 1, "{status}");
    client.reply("workflow_claim", &claim)?;
    let resumed = client.reply("workflow_status", &status_input)?;
    assert!(
        resumed.contains("active · assignment") && !resumed.contains("Check the settlement date."),
        "{resumed}"
    );
    let wrong = json!({"assignment":id,"position":position,"outputs":{"review":{"count":0}}});
    let (_, failed) = client.call("workflow_submit", &wrong)?;
    assert!(failed);
    let status = client.reply("workflow_status", &status_input)?;
    assert!(
        status.contains("Rejected · correct and retry this step: ") && status.contains("count"),
        "{status}"
    );
    let submit = json!({"assignment":id,"position":position,"outputs":{"review":{"count":2}}});
    let progress = client.reply("workflow_submit", &submit)?;
    assert!(
        progress.contains("complete") && !progress.contains("ready · assignment"),
        "{progress}"
    );
    check_audit_result(&mut client, run)
}

fn check_audit_result(client: &mut Client, run: i64) -> Result<()> {
    let status = client.reply("workflow_status", &json!({"run":run}))?;
    assert!(
        !status.contains("Rejected") && !status.contains("Check the settlement date."),
        "{status}"
    );
    assert!(status.contains("complete") && !status.contains("coordinator"), "{status}");
    let output = after(&status, "review #")?.parse::<i64>()?;
    let content = client.reply("workflow_output", &json!({"output":output}))?;
    assert_eq!(content, "count: 2");
    let partial = client.reply("workflow_output", &json!({"output":output,"limit":5}))?;
    assert_eq!(partial, "count\nMore results — repeat with offset=5.");
    let rest = client.reply("workflow_output", &json!({"output":output,"offset":5}))?;
    assert_eq!(rest, ": 2");
    let diff = client.reply("workflow_diff", &json!({"run":run}))?;
    assert!(!diff.contains("baseline"));
    Ok(())
}

#[test]
fn a_merge_conflict_keeps_the_coordinator_and_recovery_visible_to_the_lead() -> Result<()> {
    let place = made("text-conflict")?;
    let mut setup = Agent::at(&place)?;
    let outputs = json!({"files":{"type":"patch","description":"Correct the calculation."}});
    let change = task("change/amount", &outputs);
    setup.reply("catalog_save", &json!({"item":change}))?;
    let group = |name| {
        json!({"name":name,"tasks":["change/amount"],
        "scope":["bank.py"],"objective":"Update the amount."})
    };
    let run = setup.start_flow(&json!([{"name":"fix","groups":[group("bank"),group("fees")]}]))?;
    let groups = &run["stages"][0]["assignments"];
    for (index, agent) in ["author", "editor"].into_iter().enumerate() {
        let id = &groups[index]["id"];
        let claim = setup.claim(id, agent)?;
        std::fs::write(super::checkout(&claim)?.join("bank.py"), format!("amount = {index}\n"))?;
        setup.reply("workflow_submit", &json!({"assignment":id,"position":1,"outputs":{}}))?;
    }
    let mut lead = Client::at(&place)?;
    let ready = lead.reply("workflow_status", &json!({"run": run["id"]}))?;
    assert!(
        ready.contains("Main agent review")
            && ready.contains("workflow_claim")
            && !ready.contains("Start one agent"),
        "{ready}"
    );
    let claim = json!({"assignment":groups[2]["id"],"agent":"merger"});
    let brief = lead.reply("workflow_claim", &claim)?;
    assert!(brief.contains("Resolve conflicts: bank.py"), "{brief}");
    let status = lead.reply("workflow_status", &json!({"run":run["id"]}))?;
    assert_eq!(after(&status, "conflict · assignment ")?, groups[2]["id"]);
    assert!(
        status.contains("merger")
            && status.contains("workflow_claim")
            && status.contains("stage them in the review checkout"),
        "{status}"
    );
    assert_eq!(lead.reply("workflow_brief", &json!({"assignment":groups[2]["id"]}))?, brief);
    Ok(())
}

#[test]
fn a_graph_reply_drives_notes_links_and_a_flow_without_internal_metadata() -> Result<()> {
    let mut client = Client::at(&made("text-graph")?)?;
    let policy = "The bank must save a transfer before settlement.";
    let order = "Save the transfer.";
    let body = GOAL.replace("Clerks can trace each transfer by ID.", &format!("{policy} {order}"));
    client.reply("docs_save", &json!({"id":"goal","template":"goal","body":body,"files":[]}))?;
    let ontology = json!({"ontology":"payments","revision":"new","definition":{
        "description":"Who saves transfers?","construction":"Link banks to transfers.",
        "types":{"Actor":{"description":"A participant"},"Record":{"description":"A transfer"}},
        "relations":[{"from":"Actor","verb":"save","to":"Record"}]}});
    let saved = client.reply("ontology_save", &ontology)?;
    let schema = client.reply("ontology_read", &json!({"ontology":"payments"}))?;
    assert_eq!(revision(&schema)?, revision(&saved)?);
    assert!(schema.contains("Actor — save → Record"));
    let senses = client.reply("knowledge_senses", &json!({"terms":[{"name":"bank","pos":"n"}]}))?;
    assert!(senses.contains("-n") && senses.contains("WordNet"), "{senses}");
    let create = json!({"action":"create","name":"ledger","purpose":"Follow transfers.","ontology":"payments"});
    let graph = client.reply("knowledge_manage", &create)?;
    let graphs = client.reply("knowledge_graphs", &json!({}))?;
    let selected = after(&graphs, "Graph: ")?;
    assert_eq!(selected, "ledger");
    assert!(graphs.contains("payments") && !graphs.contains("revision"));
    client.refused("knowledge_read", &json!({"graph":"Ledger"}), selected)?;
    let claim = json!({"triple":{"subject":"bank","predicate":"save","object":"transfer","mode":"required"},
        "source":{"quote":policy},"rule":{"effect":"require","before":"settlement","target":"saved","value":"true"}});
    let update = json!({"graph":"ledger","revision":revision(&graph)?,
        "entities":{"bank":{"type":"Actor"},"transfer":{"type":"Record"}},"claims":[claim]});
    let receipt = client.reply("knowledge_save", &update)?;
    let id = after(&receipt, "Assertion IDs: ")?;
    let summary = client.reply("knowledge_read", &json!({"graph":selected,"summary":true}))?;
    assert!(summary.contains("bank — save → transfer") && !summary.contains(id), "{summary}");
    let check = json!({"graph":"ledger","scenario":{"action":"settlement","saved":false}});
    let evaluation = client.reply("knowledge_evaluate", &check)?;
    assert!(evaluation.contains("violation") && evaluation.contains(policy), "{evaluation}");
    let target = json!({"assertion":id});
    let note = json!({"graph":"ledger","revision":revision(&receipt)?,"target":target,"text":"Confirm this rule."});
    let comment = client.reply("knowledge_note", &note)?;
    let notes = client.reply("knowledge_notes", &json!({"graph":"ledger"}))?;
    assert!(
        notes.contains(after(&comment, "note ")?) && notes.contains("Confirm this rule."),
        "{notes}"
    );
    let link = json!({"graph":"ledger","revision":revision(&notes)?,
        "add":[{"target":target,"location":{"path":"bank.py","declaration":"save"}}]});
    client.reply("knowledge_link", &link)?;
    let full = client.reply("knowledge_read", &json!({"graph":"ledger"}))?;
    assert!(
        full.contains(id) && full.contains("bank.py:1") && !full.contains("fingerprint"),
        "{full}"
    );
    check_flow(&mut client, order)
}

fn check_flow(client: &mut Client, order: &str) -> Result<()> {
    let input = json!({"name":"record","revision":"new","source":{"quote":order},
        "definition":{"description":"Record a transfer.","start":"save",
        "initial":{"saved":0},"scenarios":{"two":{"count":2}},
        "steps":{"save":{"node":{"graph":"ledger","entity":"bank"},"set":{"saved":"saved + 1"},
            "exit":{"branch":{"test":"saved < count","yes":"save","no":"finished"}}},
            "finished":{"node":{"graph":"ledger","entity":"transfer"},"exit":{"end":"Recorded"}}}}});
    let receipt = client.reply("flows_save", &input)?;
    let read = client.reply("flows_read", &json!({"name":"record"}))?;
    assert_eq!(revision(&receipt)?, revision(&read)?);
    assert!(read.contains("ledger / bank"), "{read}");
    let trace = client.reply(
        "flows_run",
        &json!({"name":"record","revision":revision(&read)?,"scenario":"two"}),
    )?;
    assert!(trace.contains("Recorded") && trace.contains("1. save"), "{trace}");
    assert!(trace.contains("yes") && trace.contains("no") && trace.contains("saved=2"), "{trace}");
    Ok(())
}
