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

#[test]
fn navigation_tracks_replacements_in_one_session() -> Result<()> {
    use std::fs::{File, create_dir, remove_file, rename};
    let place = made("replacement")?;
    let folder = place.join("ledger");
    create_dir(&folder)?;
    write(folder.join("base.py"), "def base(): pass\n")?;
    let mut agent = Agent::at(&place)?;
    let args = json!({"targets":["ledger"],"depth":2,"kind":"function"});
    let outline = "code_outline";
    let before = agent.reply(outline, &args)?;
    let file = folder.join("fees.py");
    let original = "def fee(): return 1\n";
    let updated = "def tax(): return 2\n";
    write(&file, original)?;
    assert!(agent.reply(outline, &args)?.to_string().contains("fee()"));
    let replacement = folder.join("replacement");
    write(&replacement, updated)?;
    File::options().write(true).open(&replacement)?.set_modified(file.metadata()?.modified()?)?;
    rename(replacement, &file)?;
    let after = agent.reply(outline, &args)?;
    assert!(after.to_string().contains("tax()"), "{after}");
    assert!(!after.to_string().contains("fee()"), "{after}");
    let search = agent.reply("code_search", &json!({"query":"tax","limit":1}))?;
    assert_eq!(item(&search, "match")?["target"], "ledger/fees.py:1");
    let page = agent.reply("code_expand", &json!({"targets":["ledger/fees.py:1"]}))?;
    assert_eq!(item(&page, "selected")?["source"], updated.trim_end());
    remove_file(file)?;
    assert_eq!(agent.reply(outline, &args)?["files"], before["files"]);
    Ok(())
}

#[test]
fn impact_tracks_an_edited_renamed_and_removed_caller() -> Result<()> {
    use std::fs::{remove_file, rename};

    let place = made("live-caller")?;
    let shop = place.join("shop.py");
    let store = place.join("store.py");
    write(place.join("bank.py"), "def save(amount): return amount\n\ndef load(): return 1\n")?;
    write(&shop, "from bank import save\n\ndef pay(): return save(1)\n")?;
    let mut agent = Agent::at(&place)?;
    let mut check = |target: &str, expected: &[&str]| -> Result<()> {
        let page = agent.reply("code_impact", &json!({"targets":[target]}))?;
        let mut actual = targets(&page)?;
        actual.sort_unstable();
        assert_eq!(actual, expected, "{target}: {page}");
        Ok(())
    };
    check("bank.py:1", &["shop.py", "shop.py:3"])?;
    check("bank.py:3", &[])?;

    write(&shop, "from bank import load\n\ndef pay(): return load()\n")?;
    check("bank.py:1", &[])?;
    check("bank.py:3", &["shop.py", "shop.py:3"])?;

    rename(&shop, &store)?;
    check("bank.py:3", &["store.py", "store.py:3"])?;
    remove_file(store)?;
    check("bank.py:3", &[])
}

#[test]
fn unchanged_caller_follows_a_moved_dependency() -> Result<()> {
    let place = made("moved-dependency")?;
    write(place.join("shop.py"), "from bank import save\n\ndef pay(): return save(1)\n")?;
    let bank = place.join("bank.py");
    write(&bank, "def save(amount): return amount\n")?;
    let mut agent = Agent::at(&place)?;
    let args = json!({"targets":["shop.py:3"],"depth":1});
    let before = agent.reply("code_expand", &args)?;
    assert_eq!(item(&before, "dependency")?["target"], "bank.py:1");
    write(bank, "def fee(): return 2\n\ndef save(value): return value + fee()\n")?;
    let after = agent.reply("code_expand", &args)?;
    let updated = item(&after, "dependency")?;
    assert_eq!(updated["target"], "bank.py:3");
    assert_eq!(updated["source"], "def save(value): return value + fee()");
    Ok(())
}

#[test]
fn switching_projects_preserves_isolation_and_recovers_after_failure() -> Result<()> {
    let first = made("first-ledger")?;
    let second = made("second-ledger")?;
    let file = "bank.py";
    let body = "def charge(): return 42";
    write(second.join(file), body)?;
    let mut agent =
        Agent::start(std::process::Command::new(env!("CARGO_BIN_EXE_mcp")).arg("--anywhere"))?;
    let args = |directory: &std::path::Path| json!({"directory":directory,"targets":["bank.py:1"]});
    let expand = "code_expand";
    let initial = agent.reply(expand, &args(&first))?;
    assert!(agent.call(expand, &args(&first.join("missing")))?.1);
    assert_eq!(agent.reply(expand, &args(&first))?, initial);
    let other = agent.reply(expand, &args(&second))?;
    assert_eq!(item(&other, "selected")?["source"], body);
    assert_eq!(agent.reply(expand, &args(&first))?, initial);
    Ok(())
}

#[test]
fn rust_caller_follows_a_redirected_inline_export() -> Result<()> {
    let place = super::empty_repository("inline-redirect")?;
    write(place.join("Cargo.toml"), "[package]\nname='demo'\nversion='0.1.0'\nedition='2024'\n")?;
    let src = place.join("src");
    std::fs::create_dir(&src)?;
    write(src.join("first.rs"), "pub fn leaf() -> u8 { 1 }\n")?;
    write(src.join("other.rs"), "pub fn leaf() -> u8 { 2 }\n")?;
    write(src.join("caller.rs"), "pub fn read() -> u8 { crate::raw::leaf() }\n")?;
    let mut agent = Agent::at(&place)?;
    for (module, value) in [("first", 1), ("other", 2), ("first", 1)] {
        let export = format!(
            "mod first; mod other; mod caller;\npub mod raw {{ pub use crate::{module}::leaf; }}\n"
        );
        write(src.join("lib.rs"), export)?;
        let args = json!({"targets":["src/caller.rs:1"],"depth":1});
        let page = agent.reply("code_expand", &args)?;
        let dependency = item(&page, "dependency")?;
        assert_eq!(dependency["target"], format!("src/{module}.rs:1"), "{page}");
        assert_eq!(dependency["source"], format!("pub fn leaf() -> u8 {{ {value} }}"));
    }
    Ok(())
}

#[cfg(unix)]
#[test]
fn anywhere_rechecks_the_search_root_before_reusing_an_index() -> Result<()> {
    use std::{fs::remove_file, os::unix::fs::symlink};

    let first = made("search-root-first")?;
    let second = made("search-root-second")?;
    let link = super::empty_repository("search-root-link")?.join("current");
    let body = "def charge(): return 42";
    write(second.join("bank.py"), body)?;
    let mut agent =
        Agent::start(std::process::Command::new(env!("CARGO_BIN_EXE_mcp")).arg("--anywhere"))?;
    let args = json!({"directory": link, "targets": ["bank.py:1"]});
    let expand = "code_expand";
    symlink(&first, &link)?;
    let initial = agent.reply(expand, &args)?;
    remove_file(&link)?;
    symlink(&second, &link)?;
    let other = agent.reply(expand, &args)?;
    assert_eq!(item(&other, "selected")?["source"], body);
    remove_file(&link)?;
    for kind in ["not_found", "invalid_argument"] {
        if kind == "invalid_argument" {
            write(&link, "file")?;
        }
        let (text, failed) = agent.call(expand, &args)?;
        assert!(failed, "{text}");
        let error: Value = serde_json::from_str(&text)?;
        assert_eq!(error["kind"], kind, "{error}");
        let message = error["message"].as_str().context("missing message")?;
        assert!(
            message.contains("directory") && !message.contains("search-root-link"),
            "{message}"
        );
    }
    remove_file(&link)?;
    symlink(&first, &link)?;
    assert_eq!(agent.reply(expand, &args)?, initial);
    Ok(())
}

#[cfg(unix)]
#[test]
fn live_tools_refuse_linked_storage_and_recover() -> Result<()> {
    let place = made("linked-storage")?;
    let mut agent = Agent::at(&place)?;
    let args = json!({"targets":["bank.py"]});
    let before = agent.reply("code_outline", &args)?;
    let journal = place.join("arch/arch.db-journal");
    std::os::unix::fs::symlink(place.join(".git/private-target"), &journal)?;
    for (name, input) in
        [("code_outline", &args), ("docs_read", &json!({})), ("workflow_status", &json!({}))]
    {
        let (text, failed) = agent.call(name, input)?;
        assert!(failed, "{name}");
        assert_eq!(
            serde_json::from_str::<Value>(&text)?["kind"],
            "permission_denied",
            "{name}: {text}"
        );
        assert!(!text.contains("private-target"));
    }
    std::fs::remove_file(journal)?;
    assert_eq!(agent.reply("code_outline", &args)?, before);
    Ok(())
}

#[cfg(unix)]
#[test]
#[ignore = "requires the optional embedding model installed with linter search init"]
fn search_observes_model_eviction_and_restoration() -> Result<()> {
    use std::{
        fs::{create_dir_all, remove_file},
        os::unix::fs::symlink,
        process::Command,
    };
    let place = made("model-eviction")?;
    let cache = place.join(".git/cache");
    let local = cache.join("opentyped/linter");
    create_dir_all(&local)?;
    let blobs = download::Cache::locate()?.directory().join("content-v2");
    let link = local.join("content-v2");
    symlink(&blobs, &link)?;
    let mut agent = Agent::start(
        Command::new(env!("CARGO_BIN_EXE_mcp")).arg("-C").arg(&place).env("XDG_CACHE_HOME", &cache),
    )?;
    let args = json!({"query":"calculate billing cost"});
    let first = agent.reply("code_search", &args)?;
    assert!(!first["files"].as_array().context("files")?.is_empty());
    remove_file(&link)?;
    let offline = agent.reply("code_search", &args)?;
    assert_eq!(offline["files"], json!([]));
    assert!(!link.exists());
    symlink(&blobs, &link)?;
    assert_eq!(agent.reply("code_search", &args)?, first);
    Ok(())
}
