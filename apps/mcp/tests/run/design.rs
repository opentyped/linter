//! A second agent can verify the design against the same Goal and live implementation.
use super::{Agent, docs::GOAL, made};
use anyhow::Result;
use serde_json::{Value, json};
use std::fs::write;

const SAVE: &str = "The bank saves a transfer.";
const POLICY: &str = "The bank must save a transfer before settlement.";
const REVIEW: &str = "A clerk reviews the batch.";
const ORDER: &str = "Save every transfer in the batch, then request the clerk's review.";

fn model(agent: &mut Agent) -> Result<Value> {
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
    let args = json!({"revision":"new","claims":claims});
    let saved = agent.reply("knowledge_save", &args)?;
    assert_eq!(saved["pending"], json!([]));
    agent.refused("knowledge_save", &args, "stale_revision")?;
    Ok(saved)
}

fn batch(agent: &mut Agent, receipt: &Value) -> Result<()> {
    let ids = &receipt["assertions"];
    let mut order = json!({
        "revision":receipt["revision"], "name":"batch", "source":{"quote":ORDER},
        "definition":{"description":"Record each transfer.", "start":"save",
            "scenarios":{"two":{"count":2}}, "initial":{"saved":0},
            "steps":{
                "save":{"assertion":ids[0],"set":{"saved":"saved + 1"},
                    "exit":{"branch":{"test":"saved < count","yes":"save","no":"finished"}}},
                "finished":{"assertion":ids[2],"exit":{"end":"Recorded"}}
            }}
    });
    agent.refused("flows_save", &order, "positive unconditional")?;
    order["definition"]["steps"]["finished"]["assertion"].clone_from(&ids[3]);
    let flow = agent.reply("flows_save", &order)?;
    let link = json!({"target":{"step":{"flow":"batch","step":"save"}},
        "location":{"path":"bank.py","declaration":"save"}});
    agent.reply("knowledge_link", &json!({"revision":flow["revision"],"add":[link]}))?;
    Ok(())
}

#[test]
fn trace_a_goal_through_a_repeated_step_to_the_current_declaration() -> Result<()> {
    let place = made("knowledge")?;
    let mut writer = Agent::at(&place)?;
    let body = GOAL.replace(
        "Clerks can trace each transfer by ID.",
        &format!("{SAVE} {POLICY} {REVIEW} {ORDER}"),
    );
    let goal = json!({"id":"goal","template":"goal","body":body,"files":[]});
    let original = writer.reply("docs_save", &goal)?;
    let receipt = model(&mut writer)?;
    batch(&mut writer, &receipt)?;
    drop(writer);

    let mut reader = Agent::at(&place)?;
    let route = json!({"name":"batch","scenario":"two"});
    let trace = reader.reply("flows_run", &route)?;
    assert_eq!(trace["frames"][0]["decision"], true);
    assert_eq!(trace["frames"][1]["decision"], false);
    assert_eq!(trace["frames"][1]["state"]["saved"], 2);
    assert_eq!(trace["outcome"], "Recorded");
    let check = json!({"scenario":{"action":"settlement","saved":false}});
    let policy = reader.reply("knowledge_evaluate", &check)?;
    assert_eq!(policy["results"][0]["state"], "violation");
    let location = json!({"path":"bank.py","declaration":"save","depth":0});
    for (code, state) in [
        ("\n\ndef save(amount):\n    return amount\n", "current"),
        ("def save(amount):\n    return amount + 1\n", "changed"),
        ("def other():\n    pass\n", "missing"),
    ] {
        write(place.join("bank.py"), code)?;
        let view = reader.reply("knowledge_read", &location)?;
        assert_eq!(view["references"][0]["status"]["state"], state);
        assert_eq!(view["edges"][0]["members"], json!([receipt["assertions"][0]]));
    }
    let changed = json!({"id":"goal","template":"goal","body":GOAL,"files":[],
        "revision":original["revision"]});
    reader.reply("docs_save", &changed)?;
    reader.refused("flows_run", &route, "citation")?;
    reader.refused("knowledge_evaluate", &check, "citation")?;
    Ok(())
}
