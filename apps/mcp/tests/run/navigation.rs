//! Depth controls source visibility. Continuation offsets must not lose or repeat results.
use super::{Agent, item, made};
use anyhow::{Context as _, Result};
use serde_json::{Value, json};
use std::{fmt::Write as _, fs::write};

fn dependency<'a>(page: &'a Value, target: &str, signature: &str) -> Result<&'a Value> {
    let items = page["files"][0]["items"].as_array().context("no declarations")?;
    let entry = items
        .iter()
        .find(|i| i["target"] == target)
        .with_context(|| format!("missing {target} in {page}"))?;
    assert_eq!(entry["role"], "dependency");
    assert!(entry["label"].as_str().is_some_and(|s| s.contains(signature)), "{entry}");
    Ok(entry)
}

#[test]
fn depth_moves_the_boundary_between_source_and_signatures() -> Result<()> {
    let place = made("depth")?;
    let leaf = "def tax(amount):\n    return amount / 10";
    let direct = "def total(amount):\n    return amount + tax(amount)";
    let selected = "def charge(amount):\n    return total(amount)";
    write(place.join("bank.py"), format!("{leaf}\n\n{direct}\n\n{selected}\n"))?;
    let mut agent = Agent::at(&place)?;
    let expand = |depth: u32| json!({"targets":["bank.py:7"],"depth":depth});
    let zero = agent.reply("code_expand", &expand(0))?;
    let one = agent.reply("code_expand", &expand(1))?;
    for page in [&zero, &one] {
        assert_eq!(item(page, "selected")?["source"], selected);
        assert!(!page.to_string().contains("return amount / 10"), "{page}");
    }
    let signature = dependency(&zero, "bank.py:4", "total(amount)")?;
    assert!(signature.get("source").is_none());
    let body = dependency(&one, "bank.py:4", "total(amount)")?;
    assert_eq!(body["source"], direct);
    assert_eq!(body["line"], 4);
    assert_eq!(body["label"], signature["label"]);
    assert!(dependency(&one, "bank.py:1", "tax(amount)")?.get("source").is_none());
    Ok(())
}

#[test]
fn search_pages_cover_each_matching_target_once() -> Result<()> {
    let place = made("search-pages")?;
    for name in ["cash", "credit"] {
        write(place.join(format!("{name}.py")), "def save(amount):\n    return amount\n")?;
    }
    let mut agent = Agent::at(&place)?;
    let mut targets = Vec::new();
    let mut offset = 0;
    for index in 0..3 {
        let args = json!({"query":"save","limit":1,"offset":offset});
        let page = agent.reply("code_search", &args)?;
        assert_eq!(page["files"].as_array().context("no files")?.len(), 1);
        assert_eq!(page["files"][0]["items"].as_array().context("no items")?.len(), 1);
        targets.push(item(&page, "match")?["target"].as_str().context("no target")?.to_owned());
        assert_eq!(page.get("next").is_some(), index < 2, "{page}");
        let Some(next) = page.get("next") else { break };
        let next = next.as_u64().context("invalid continuation")?;
        assert!(next > offset);
        offset = next;
    }
    targets.sort();
    assert_eq!(targets, ["bank.py:1", "cash.py:1", "credit.py:1"]);
    Ok(())
}

#[test]
fn expand_pages_reassemble_the_exact_file_with_line_numbers() -> Result<()> {
    let place = made("source-pages")?;
    let mut text = String::from("payments = '''\n");
    let row = "€ ".repeat(150);
    for n in 0..80 {
        writeln!(text, "{n}: {row}")?;
    }
    text.push_str("'''\n");
    write(place.join("ledger.py"), &text)?;
    let mut agent = Agent::at(&place)?;
    let mut received = String::new();
    let mut offset = 0;
    loop {
        let args = json!({"targets":["ledger.py"],"offset":offset});
        let page = agent.reply("code_expand", &args)?;
        let items = page["files"][0]["items"].as_array().context("missing source page")?;
        for chunk in items {
            assert_eq!(chunk["role"], "selected");
            assert_eq!(chunk["target"], "ledger.py");
            assert_eq!(chunk["line"], received.lines().count() + 1);
            received.push_str(chunk["source"].as_str().context("missing source")?);
        }
        let Some(next) = page.get("next") else { break };
        let next = next.as_u64().context("invalid continuation")?;
        assert!(next > offset && next <= text.lines().count() as u64, "unexpected offset {next}");
        offset = next;
    }
    assert!(offset > 0, "expected a continuation");
    assert_eq!(received, text);
    Ok(())
}

#[test]
fn startup_queries_find_programs_despite_symbol_and_documentation_collisions() -> Result<()> {
    let place = made("programs")?;
    for app in ["client", "server"] {
        std::fs::create_dir_all(place.join(app))?;
        write(place.join(app).join("main.rs"), "fn main() {}\n")?;
    }
    write(place.join("build.rs"), "fn main() {}\n")?;
    write(place.join("README.md"), "An entry point\n")?;
    write(place.join("level.rs"), "enum Level {\n Entrypoint,\n}\n")?;
    let mut agent = Agent::at(&place)?;
    for query in ["entrypoint", "entry point", "entry-point", "where does the application start"] {
        let result = agent.reply("code_search", &json!({"query":query,"limit":2}))?;
        let mut targets = targets(&result)?;
        targets.sort_unstable();
        assert_eq!(targets, ["client/main.rs:1", "server/main.rs:1"], "{query}: {result}");
    }
    let named = agent.reply("code_search", &json!({"query":"server entrypoint"}))?;
    assert_eq!(targets(&named)?.first(), Some(&"server/main.rs:1"));
    let scoped = agent.reply("code_search", &json!({"query":"entrypoint","within":"client"}))?;
    assert_eq!(targets(&scoped)?, ["client/main.rs:1"]);
    let qualified = agent.reply("code_search", &json!({"query":"Level::Entrypoint"}))?;
    assert_eq!(targets(&qualified)?, ["level.rs:2"]);
    Ok(())
}

fn targets(page: &Value) -> Result<Vec<&str>> {
    page["files"]
        .as_array()
        .context("missing files")?
        .iter()
        .flat_map(|group| group["items"].as_array().into_iter().flatten())
        .map(|item| item["target"].as_str().context("missing target"))
        .collect()
}
