//! A second agent can verify the design against the same Goal and live implementation.
use super::{Agent, Client, docs::GOAL, made};
use anyhow::{Context as _, Result};
use serde_json::{Value, json};
use std::fs::write;

const SAVE: &str = "The bank saves a transfer.";
const POLICY: &str = "The bank must save a transfer before settlement.";
const REVIEW: &str = "A clerk reviews the batch.";
const ORDER: &str = "Save every transfer in the batch, then request the clerk's review.";

fn settlement(agent: &mut Agent) -> Result<Value> {
    let structure = json!({
        "revision":"new","ontology":"payments",
        "definition":{"description":"Who records and reviews transfers?",
            "construction":"Connect the responsible bank and clerk to the records they save or review.",
            "types":{"Actor":{"description":"A participant","properties":{"branches":{"kind":"list"}}},
                     "Record":{"description":"An item on file"}},
            "relations":[{"from":"Actor","verb":"save","to":"Record"},
                         {"from":"Actor","verb":"review","to":"Record"},
                         {"from":"Actor","verb":"email","to":"Actor"}]}
    });
    let model = agent.reply("ontology_save", &structure)?;
    let catalog = agent.reply("ontology_read", &json!({}))?;
    assert_eq!(catalog["ontologies"]["payments"]["revision"], model["revision"]);
    assert_eq!(agent.reply("knowledge_graphs", &json!({}))?["graphs"], json!([]));
    let create = json!({"action":"create","name":"settlement",
        "ontology":"payments","purpose":"Follow a batch"});
    let prepared = agent.reply("knowledge_manage", &create)?;
    assert_eq!(prepared["graph"], "settlement");
    let graphs = agent.reply("knowledge_graphs", &json!({}))?;
    let entry = json!({"name":"settlement","ontology":"payments",
        "purpose":"Follow a batch","versions":[]});
    assert_eq!(graphs["graphs"], json!([entry]));
    let schema = agent.reply("ontology_read", &json!({"ontology":"payments"}))?;
    assert_eq!(schema["revision"], model["revision"]);
    assert_eq!(schema["definition"], structure["definition"]);
    assert_eq!(schema["graphs"], json!(["settlement"]));
    Ok(prepared)
}

fn model(agent: &mut Agent) -> Result<Value> {
    let prepared = settlement(agent)?;
    let subject = json!({"subject":"bank","predicate":"save","object":"transfer"});
    let mut required = subject.clone();
    required["mode"] = json!("required");
    let claims = json!([
        {"triple":subject, "source":{"quote":SAVE}},
        {"triple":required, "source":{"quote":POLICY},
            "rule":{"effect":"require","before":"settlement","target":"saved","value":"true"}},
        {"triple":{"subject":"bank","predicate":"email","object":"clerk"},
            "proposal":"Should clerks get a receipt?"},
        {"triple":{"subject":"clerk","predicate":"review","object":"batch"},
            "source":{"quote":REVIEW}}
    ]);
    let args = json!({"revision":prepared["revision"], "graph":prepared["graph"],
            "entities":{"bank":{"type":"Actor"},"clerk":{"type":"Actor"},
                        "transfer":{"type":"Record"},"batch":{"type":"Record"}},"claims":claims});
    let mut invalid = args.clone();
    invalid["claims"][3]["triple"]["subject"] = json!("batch");
    agent.refused("knowledge_save", &invalid, "does not allow")?;
    let mut isolated = args.clone();
    isolated["claims"] = json!([args["claims"][0], args["claims"][1], args["claims"][3]]);
    agent.refused("knowledge_save", &isolated, "disconnected")?;
    let saved = agent.reply("knowledge_save", &args)?;
    assert_eq!(saved["pending"], json!([]));
    agent.refused("knowledge_save", &args, "stale_revision")?;
    Ok(saved)
}

fn batch(agent: &mut Agent, receipt: &Value) -> Result<Value> {
    let mut order = json!({
        "revision":"new", "name":"batch", "source":{"quote":ORDER},
        "definition":{"description":"Record each transfer.", "start":"save",
            "scenarios":{"two":{"count":2}}, "initial":{"saved":0},
            "steps":{
                "save":{"node":{"graph":"settlement","entity":"bank"},"set":{"saved":"saved + 1"},
                    "exit":{"branch":{"test":"saved < count","yes":"save","no":"finished"}}},
                "finished":{"node":{"graph":"settlement","entity":"teller"},"exit":{"end":"Recorded"}}
            }}
    });
    agent.refused("flows_save", &order, "needs node teller")?;
    order["definition"]["steps"]["finished"]["node"]["entity"] = json!("clerk");
    let mut mismatch = order.clone();
    mismatch["definition"]["ontology"] = json!("reporting");
    agent.refused("flows_save", &mismatch, "definition")?;
    let flow = agent.reply("flows_save", &order)?;
    let mut copy = json!({"action":"copy","name":"review","revision":receipt["revision"]});
    agent.refused("knowledge_manage", &copy, "select a graph")?;
    copy["graph"] = json!("settlement");
    let review = agent.reply("knowledge_manage", &copy)?;
    let unused = agent.reply("flows_read", &json!({"graph":"review"}))?;
    assert_eq!(unused["flows"], json!([]));

    order["revision"].clone_from(&flow["revision"]);
    order["definition"]["steps"]["finished"]["node"]["graph"] = json!("review");
    let revised = agent.reply("flows_save", &order)?;
    agent.refused("flows_save", &order, "stale_revision")?;
    let ids = &receipt["assertions"];
    let remove = json!({"graph":"review","revision":review["revision"],
        "remove":[ids[2],ids[3]],"entities":{"clerk":null,"batch":null}});
    agent.refused("knowledge_save", &remove, "needs node clerk")?;
    Ok(revised)
}

fn link_implementation(agent: &mut Agent, receipt: &Value, flow: &Value) -> Result<Value> {
    let location = json!({"path":"bank.py","declaration":"save"});
    let step = json!({"target":{"step":{"flow":"batch","step":"save"}},"location":location});
    let link = json!({"flow":"batch","revision":flow["revision"],"add":[step]});
    agent.reply("knowledge_link", &link)?;
    let claim = json!({"target":{"assertion":receipt["assertions"][0]},"location":location});
    let link = json!({"graph":"settlement","revision":receipt["revision"],"add":[claim]});
    agent.reply("knowledge_link", &link)
}

fn check_overview(reader: &mut Agent, edit: &Value) -> Result<()> {
    let page = reader.reply(
        "knowledge_read",
        &json!({"graph":"settlement","overview":true,"limit":1,"depth":0}),
    )?;
    assert_eq!(page["ontology"], "payments");
    assert_eq!(page["containers"], edit["containers"]);
    assert_eq!(page["purpose"], "Follow a batch");
    assert_eq!(page["entities"]["clerk"]["type"], "Actor");
    assert!(page.get("flows").is_none());
    assert_eq!(page["overview"], json!([edit["overview"][0]]));
    assert_eq!(page["next"], 1);
    let query = json!({"graph":"settlement","overview":true,"summary":true});
    let summary = reader.reply("knowledge_read", &query)?;
    assert_eq!(summary["overview"], edit["overview"]);
    assert_eq!(summary["matches"], 2);
    Ok(())
}

fn check_properties(client: &mut Client, branches: &[String]) -> Result<()> {
    for query in [
        json!({"graph":"settlement","summary":true}),
        json!({"graph":"settlement","overview":true}),
        json!({"graph":"settlement","overview":true,"limit":1,"offset":1}),
    ] {
        let page = client.reply("knowledge_read", &query)?;
        assert!(page.contains("focus=\"bank\"") && !page.contains("Branch 48"), "{page}");
    }
    let detail = client.reply("knowledge_read", &json!({"graph":"settlement","focus":"bank"}))?;
    assert!(branches.iter().all(|branch| detail.contains(branch)), "{detail}");
    Ok(())
}

fn run_batch(reader: &mut Agent, selection: &Value) -> Result<Value> {
    let library = reader.reply("flows_read", &json!({}))?;
    assert_eq!(library["flows"][0]["name"], "batch");
    assert_eq!(library["flows"][0]["graphs"], json!(["review", "settlement"]));
    let visits = reader.reply("flows_read", &json!({"graph":"review","entity":"clerk"}))?;
    assert_eq!(visits["flows"], library["flows"]);
    let unused = reader.reply("flows_read", &json!({"graph":"settlement","entity":"clerk"}))?;
    assert_eq!(unused["flows"], json!([]));
    let batch = reader.reply("flows_read", selection)?;
    let current = &batch["current"];
    assert!(current["definition"].get("ontology").is_none());
    assert_eq!(current["nodes"]["finished"]["kind"], "Actor");
    assert_eq!(current["source"]["quote"], ORDER);
    assert_eq!(current["source_stale"], false);
    let route = json!({"name":"batch","scenario":"two","revision":current["revision"]});
    let trace = reader.reply("flows_run", &route)?;
    assert_eq!(trace["frames"][0]["node"], json!({"graph":"settlement","entity":"bank"}));
    assert_eq!(trace["frames"][0]["decision"], true);
    assert_eq!(trace["frames"][1]["decision"], false);
    assert_eq!(trace["frames"][1]["state"]["saved"], 2);
    assert_eq!(trace["frames"][2]["node"], json!({"graph":"review","entity":"clerk"}));
    assert_eq!(trace["outcome"], "Recorded");
    Ok(route)
}

fn transfer_goal() -> Value {
    let body = GOAL.replace(
        "Clerks can trace each transfer by ID.",
        &format!("{SAVE} {POLICY} {REVIEW} {ORDER}"),
    );
    json!({"id":"goal","template":"goal","body":body,"files":[]})
}

#[test]
fn a_permission_uses_its_own_action_only_for_its_prerequisites() -> Result<()> {
    let mut agent = Agent::at(&made("permission")?)?;
    let permit = "The bank may save a transfer.";
    let require = "A clerk must review the transfer before the bank saves it.";
    let body =
        GOAL.replace("Clerks can trace each transfer by ID.", &format!("{permit} {require}"));
    agent.reply("docs_save", &json!({"id":"goal","template":"goal","body":body,"files":[]}))?;
    let graph = settlement(&mut agent)?;
    let saved = agent.reply("knowledge_save", &json!({
        "graph":"settlement", "revision":graph["revision"],
        "entities":{"bank":{"type":"Actor"},"clerk":{"type":"Actor"},"transfer":{"type":"Record"}},
        "claims":[
            {"triple":{"subject":"bank","predicate":"save","object":"transfer","mode":"permitted"},
             "source":{"quote":permit},"rule":{"effect":"allow","target":"transfer","value":"true"}},
            {"triple":{"subject":"clerk","predicate":"review","object":"transfer","mode":"required"},
             "source":{"quote":require},"rule":{"effect":"require","before":"save","target":"reviewed",
                 "value":"true","any":[[{"field":"action","op":"eq","value":"save"}]]}}
        ]
    }))?;
    let permission = saved["assertions"][0].as_str().context("missing permission")?;
    let guard = &saved["assertions"][1];
    agent.reply(
        "knowledge_save",
        &json!({
            "graph":"settlement","revision":saved["revision"],"prerequisites":{(permission):[guard]}
        }),
    )?;

    for (reviewed, expected) in
        [(json!(false), "blocked"), (Value::Null, "unknown"), (json!(true), "permitted")]
    {
        let check =
            json!({"graph":"settlement","scenario":{"action":"review","reviewed":reviewed}});
        let reply = agent.reply("knowledge_evaluate", &check)?;
        let rows = reply["results"].as_array().context("missing policy results")?;
        let state = |id: &Value| rows.iter().find(|row| row["id"] == *id).map(|row| &row["state"]);
        assert_eq!(state(&json!(permission)), Some(&json!(expected)));
        assert_eq!(state(guard), Some(&json!("not_applicable")));
    }
    Ok(())
}

fn expected_status(anchor: &Value) -> (&'static str, Option<usize>) {
    match anchor["path"].as_str() {
        Some("branch0.py") => ("changed", Some(1)),
        Some("branch1.py") if anchor["declaration"].is_string() => ("unavailable", None),
        Some("branch1.py") if anchor["end_line"].is_number() => ("current", Some(2)),
        Some("branch1.py") => ("changed", None),
        Some("branch2.py" | "branch64.py") => ("missing", None),
        _ => ("current", Some(1)),
    }
}

#[test]
fn each_reference_keeps_its_own_status_across_file_batches() -> Result<()> {
    let place = made("bank-links")?;
    let mut agent = Agent::at(&place)?;
    agent.reply("docs_save", &transfer_goal())?;
    let receipt = model(&mut agent)?;
    let source = "def save(amount):\n    return amount\n";
    let target = json!({"assertion":receipt["assertions"][0]});
    let mut links = vec![json!({"target":target,"location":{"path":"branch1.py"}})];
    for i in 0..65 {
        let path = format!("branch{i}.py");
        write(place.join(&path), source)?;
        links.push(json!({"target":target,"location":{"path":path,"declaration":"save"}}));
    }
    links.push(json!({"target":target,"location":{"path":"branch1.py","line":1,"end_line":2}}));
    let edit = json!({"graph":"settlement","revision":receipt["revision"],"add":links});
    agent.reply("knowledge_link", &edit)?;
    let graph = json!({"graph":"settlement"});
    let saved = agent.reply("knowledge_read", &graph)?;
    write(place.join("branch0.py"), "def save(amount):\n    return amount + 1\n")?;
    write(place.join("branch1.py"), format!("\n{source}def (\n"))?;
    std::fs::remove_file(place.join("branch2.py"))?;
    write(place.join("branch64.py"), "def other():\n    pass\n")?;
    let view = agent.reply("knowledge_read", &graph)?;
    let references = view["references"].as_array().context("missing references")?;
    assert_eq!(references.len(), links.len());
    for (i, link) in references.iter().enumerate() {
        assert_eq!(link["id"], saved["references"][i]["id"]);
        assert_eq!(saved["references"][i]["status"]["state"], "current");
        let (state, line) = expected_status(&link["anchor"]);
        assert_eq!(link["status"], json!({"state":state,"line":line}));
    }
    write(place.join("branch0.py"), source)?;
    write(place.join("branch1.py"), source)?;
    write(place.join("branch2.py"), source)?;
    write(place.join("branch64.py"), source)?;
    assert_eq!(agent.reply("knowledge_read", &graph)?, saved);
    Ok(())
}

#[test]
fn trace_a_goal_through_a_repeated_step_to_the_current_declaration() -> Result<()> {
    let place = made("knowledge")?;
    let mut writer = Agent::at(&place)?;
    let original = writer.reply("docs_save", &transfer_goal())?;
    let receipt = model(&mut writer)?;
    let flow = batch(&mut writer, &receipt)?;
    let linked = link_implementation(&mut writer, &receipt, &flow)?;
    let ids = &receipt["assertions"];
    let mut edit = json!({"graph":"settlement","revision":linked["revision"],"overview":[ids[2]]});
    writer.refused("knowledge_save", &edit, "active sourced")?;
    edit["overview"] = json!([ids[3], ids[0]]);
    edit["containers"] = json!({"Payments":["bank","transfer"],"Review":["clerk","transfer"]});
    writer.refused("knowledge_save", &edit, "duplicate container member")?;
    edit["containers"]["Review"] = json!(["clerk", "batch"]);
    let branches: Vec<_> = (1..=48).map(|id| format!("Branch {id}")).collect();
    edit["entities"] = json!({"bank":{"type":"Actor","properties":{"branches":branches}}});
    writer.reply("knowledge_save", &edit)?;
    drop(writer);

    check_properties(&mut Client::at(&place)?, &branches)?;
    let mut reader = Agent::at(&place)?;
    check_overview(&mut reader, &edit)?;
    let selection = json!({"name":"batch"});
    let route = run_batch(&mut reader, &selection)?;
    let check = json!({"graph":"settlement","scenario":{"action":"settlement","saved":false}});
    let policy = reader.reply("knowledge_evaluate", &check)?;
    assert_eq!(policy["results"][0]["state"], "violation");
    let location = json!({"graph":"settlement","path":"bank.py","declaration":"save","depth":0});
    for (code, state) in [
        ("\n\ndef save(amount):\n    return amount\n", "current"),
        ("def save(amount):\n    return amount + 1\n", "changed"),
        ("def other():\n    pass\n", "missing"),
    ] {
        write(place.join("bank.py"), code)?;
        let view = reader.reply("knowledge_read", &location)?;
        assert_eq!(view["references"][0]["status"]["state"], state);
        assert_eq!(view["edges"][0]["members"], json!([receipt["assertions"][0]]));
        let process = reader.reply("flows_read", &selection)?;
        assert_eq!(process["current"]["references"][0]["status"]["state"], state);
    }
    let changed = json!({"id":"goal","template":"goal","body":GOAL,"files":[],
        "revision":original["revision"]});
    reader.reply("docs_save", &changed)?;
    assert_eq!(reader.reply("flows_read", &selection)?["current"]["source_stale"], true);
    reader.refused("flows_run", &route, "citation")?;
    reader.refused("knowledge_evaluate", &check, "citation")?;
    Ok(())
}
