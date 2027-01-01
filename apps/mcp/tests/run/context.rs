//! A line selection must stay visible even inside a paginated declaration.
use super::targets;
use crate::{Agent, item, made};
use anyhow::{Context as _, Result};
use serde_json::{Value, json};
use std::fs::{create_dir_all, remove_file, write};

#[test]
fn a_cold_line_request_needs_no_database() -> Result<()> {
    let place = made("context-cold")?;
    let db = place.join(".stopslop/local/stopslop.db");
    remove_file(&db)?;
    let mut agent = Agent::at(&place)?;
    let request = json!({"targets":["bank.py:2"],"context":0});
    let page = agent.reply("code_expand", &request)?;
    assert_eq!(item(&page, "selected")?["source"], "    return amount");
    assert!(!db.exists(), "a preview built the index");
    agent.reply("code_outline", &json!({"targets":["bank.py"]}))?;
    assert!(db.is_file());
    Ok(())
}

#[test]
fn indexed_text_requires_an_exact_file_and_a_valid_line() -> Result<()> {
    let place = made("indexed-text")?;
    create_dir_all(place.join("notes"))?;
    write(place.join("notes/fees.txt"), "rate\nexemption")?;
    write(place.join("fees.txt"), "base")?;
    write(place.join("old-fees.txt"), "obsolete")?;
    let mut agent = Agent::at(&place)?;
    let hits = agent.reply("code_search", &json!({"query":"fees.txt"}))?;
    assert_eq!(targets(&hits)?, ["fees.txt", "notes/fees.txt"]);
    let file = json!({"targets":["notes/fees.txt"]});
    let page = agent.reply("code_expand", &file)?;
    assert_eq!(item(&page, "selected")?["source"], "rate\nexemption");
    let line = json!({"targets":["notes/fees.txt:2"]});
    for tool in ["code_expand", "code_impact"] {
        for target in ["notes", "notes:1", "notes/fees.txt:3"] {
            agent.refused(tool, &json!({"targets":[target]}), "not_found")?;
        }
        agent.refused(tool, &json!({"targets":["notes/fees.txt:0"]}), "invalid_argument")?;
    }
    assert!(targets(&agent.reply("code_impact", &line)?)?.is_empty());
    assert_eq!(targets(&agent.reply("code_expand", &line)?)?, ["notes/fees.txt:2"]);
    Ok(())
}

#[test]
fn context_tracks_ignored_installation_markers_and_visible_neighbors() -> Result<()> {
    let place = made("context-membership")?;
    let folder = place.join("tools");
    create_dir_all(&folder)?;
    write(folder.join("note.txt"), "example\n")?;
    write(place.join(".gitignore"), "pyvenv.cfg\nsecret.txt\n")?;
    write(place.join("secret.txt"), "hidden")?;
    write(place.join(".stopslop/helpers.txt"), "visible")?;
    let mut agent = Agent::at(&place)?;
    let preview = |target: &str| json!({"targets":[target],"context":0});
    let name = "code_expand";
    let note = preview("tools/note.txt:1");
    let page = agent.reply(name, &note)?;
    assert_eq!(item(&page, "selected")?["source"], "example");
    write(folder.join("pyvenv.cfg"), "")?;
    for target in ["tools/note.txt:1", "secret.txt:1", ".stopslop/local/stopslop.db:1"] {
        let (text, failed) = agent.call(name, &preview(target))?;
        assert!(failed, "{target}");
        assert_eq!(serde_json::from_str::<Value>(&text)?["kind"], "not_found");
    }
    let neighbor = agent.reply(name, &preview(".stopslop/helpers.txt:1"))?;
    assert_eq!(item(&neighbor, "selected")?["source"], "visible");
    remove_file(folder.join("pyvenv.cfg"))?;
    assert_eq!(agent.reply(name, &note)?, page);
    Ok(())
}

#[test]
fn context_honors_tracked_files_and_nested_repositories() -> Result<()> {
    let place = made("context-boundaries")?;
    let tracked = "first.txt";
    write(place.join(tracked), "tracked")?;
    let repository = git2::Repository::open(&place)?;
    let mut index = repository.index()?;
    index.add_path(std::path::Path::new(tracked))?;
    index.write()?;
    write(place.join(".gitignore"), "*.txt\n")?;
    write(place.join("private.txt"), "ignored")?;
    let nested = place.join("child");
    git2::Repository::init(&nested)?;
    write(nested.join("inside.py"), "inside")?;
    let mut agent = Agent::at(&place)?;
    let query = |targets: &[&str]| json!({"targets":targets, "context":0});
    let page = agent.reply("code_expand", &query(&["first.txt:1", "first.txt:01"]))?;
    assert_eq!(targets(&page)?, ["first.txt:1"]);
    assert_eq!(item(&page, "selected")?["source"], "tracked");
    for target in ["child/inside.py:1", "private.txt:1", "./first.txt:1", "child/../first.txt:1"] {
        let (text, failed) = agent.call("code_expand", &query(&["bank.py:1", target]))?;
        assert!(failed, "{target}");
        let error: Value = serde_json::from_str(&text)?;
        assert_eq!(error["kind"], "not_found", "{target}");
        assert!(error.get("files").is_none());
    }
    Ok(())
}

#[cfg(unix)]
#[test]
fn context_rejects_linked_sources_and_storage_without_opening_the_database() -> Result<()> {
    use std::os::unix::fs::symlink;
    let place = made("context-links")?;
    let directory = place.join("original");
    create_dir_all(&directory)?;
    write(directory.join("rate.py"), "charge = 2")?;
    symlink(&directory, place.join("folder"))?;
    symlink(directory.join("rate.py"), place.join("file.py"))?;
    let mut agent = Agent::at(&place)?;
    let query = |path: &str| json!({"targets":[path], "context":0});
    for target in ["folder/rate.py:1", "file.py:1"] {
        let (text, failed) = agent.call("code_expand", &query(target))?;
        assert!(failed && !text.contains("charge = 2"), "{target}: {text}");
    }
    let journal = place.join(".stopslop/local/stopslop.db-journal");
    symlink(place.join(".git/private-target"), &journal)?;
    let preview = query("bank.py:2");
    let (text, failed) = agent.call("code_expand", &preview)?;
    assert!(failed, "linked journal must be refused");
    assert_eq!(serde_json::from_str::<Value>(&text)?["kind"], "permission_denied");
    remove_file(journal)?;
    agent.reply("code_expand", &preview)?;
    Ok(())
}

#[test]
fn context_charges_the_batch_budget_once_per_file() -> Result<()> {
    let place = made("context-budget")?;
    let mut body = vec![b'a'; 2 * 1024 * 1024];
    body[1] = b'\n';
    body[3] = b'\n';
    let mut selections = Vec::new();
    for index in 0..8 {
        let path = format!("part-{index}.txt");
        write(place.join(&path), &body)?;
        selections.extend([format!("{path}:1"), format!("{path}:2")]);
    }
    let mut agent = Agent::at(&place)?;
    let page = agent.reply("code_expand", &json!({"targets":selections, "context":0}))?;
    assert_eq!(targets(&page)?, selections);
    selections.push("bank.py:1".into());
    let (text, failed) = agent.call("code_expand", &json!({"targets":selections,"context":0}))?;
    assert!(failed);
    assert_eq!(serde_json::from_str::<Value>(&text)?["kind"], "failed_precondition");
    Ok(())
}

#[test]
fn context_keeps_the_requested_line_inside_a_long_declaration() -> Result<()> {
    let place = made("context-declaration")?;
    let body = "    amount += 1\n    amount += 2\n    return amount";
    let padding = "    # intermediate step\n".repeat(1000);
    let file = format!("def save(amount):\n{padding}{body}\n\ndef pay(): return save(1)\n");
    write(place.join("bank.py"), file)?;
    let mut agent = Agent::at(&place)?;
    let target = "bank.py:1003";
    let expand = "code_expand";
    let normal = agent.reply(expand, &json!({"targets":[target]}))?;
    assert_eq!(item(&normal, "selected")?["target"], "bank.py:1");
    let method = item(&normal, "selected")?;
    assert_eq!(method["line"], 1);
    assert_eq!(method["end_line"], 1004);
    assert!(method["revision"].is_string());
    assert!(normal["next"].is_number());
    let page = agent.reply(expand, &json!({"targets":[target],"context":1}))?;
    assert_eq!(targets(&page)?, [target]);
    assert!(page.get("next").is_none());
    let selected = item(&page, "selected")?;
    assert_eq!(selected["line"], 1002);
    assert_eq!(selected["end_line"], 1004);
    assert_eq!(selected["revision"], method["revision"]);
    assert_eq!(selected["source"], body);
    Ok(())
}

#[test]
fn context_clips_at_file_edges_and_accepts_non_code() -> Result<()> {
    let place = made("context-edges")?;
    write(place.join("notes.txt"), "first\r\nsecond\r\nthird\r\nlast\r\n")?;
    let mut agent = Agent::at(&place)?;
    let args = json!({"targets":["notes.txt:1","notes.txt:4","notes.txt:1"],"context":1,"depth":0});
    let page = agent.reply("code_expand", &args)?;
    assert_eq!(targets(&page)?, ["notes.txt:1", "notes.txt:4"]);
    let items = &page["files"][0]["items"];
    assert_eq!(items[0]["line"], 1);
    assert_eq!(items[0]["source"], "first\nsecond");
    assert_eq!(items[1]["line"], 3);
    assert_eq!(items[1]["source"], "third\nlast");
    // Both LF excerpts identify the complete CRLF file, including its final newline.
    let revision = "cbd91c089c3c2ac02d240147ad15faab5c68d2331bc0f836361d04ecb2062415";
    assert_eq!(items[0]["revision"], revision);
    assert_eq!(items[1]["revision"], revision);
    let center = agent.reply("code_expand", &json!({"targets":["notes.txt:2"],"context":0}))?;
    assert_eq!(item(&center, "selected")?["line"], 2);
    assert_eq!(item(&center, "selected")?["source"], "second");
    assert_eq!(item(&center, "selected")?["revision"], revision);
    Ok(())
}

#[test]
fn context_keeps_long_unicode_lines_on_one_page_per_target() -> Result<()> {
    let place = made("context-unicode")?;
    let long = "€".repeat(10000);
    write(place.join("wide.txt"), format!("{long}\ncenter{long}\n{long}\n"))?;
    let mut agent = Agent::at(&place)?;
    let args = json!({"targets":["wide.txt:2"],"context":30});
    let page = agent.reply("code_expand", &args)?;
    assert_eq!(targets(&page)?, ["wide.txt:2"]);
    assert!(page.get("next").is_none());
    let selected = item(&page, "selected")?;
    assert_eq!(selected["line"], 1);
    let source = selected["source"].as_str().context("missing source")?;
    assert!(source.len() <= 16000);
    let lines = source.lines().collect::<Vec<_>>();
    assert_eq!(lines.len(), 3);
    assert!(lines[1].starts_with("center€"));
    assert!(lines.iter().all(|line| line.ends_with('…')));
    Ok(())
}

#[test]
fn context_pages_keep_distinct_targets_in_the_same_large_file() -> Result<()> {
    let place = made("context-pages")?;
    let lines = format!("{}\n", "x".repeat(1100)).repeat(25);
    write(place.join("many.txt"), lines + &"z".repeat(1_800_000))?;
    let mut agent = Agent::at(&place)?;
    let requested = (1..=25).map(|i| format!("many.txt:{i}")).collect::<Vec<_>>();
    let mut args = json!({"targets":requested,"context":0});
    let first = agent.reply("code_expand", &args)?;
    let mut found = targets(&first)?;
    assert_eq!(first["next"], found.len());
    args["offset"] = first["next"].clone();
    let rest = agent.reply("code_expand", &args)?;
    assert!(rest.get("next").is_none());
    found.extend(targets(&rest)?);
    assert_eq!(found, requested);
    Ok(())
}

#[test]
fn context_rejects_invalid_requests_and_unavailable_source() -> Result<()> {
    let place = made("context-errors")?;
    write(place.join("binary.bin"), b"x\0y")?;
    write(place.join("invalid.txt"), [0xff])?;
    write(place.join("large.txt"), vec![b'x'; 2 * 1024 * 1024 + 1])?;
    let mut agent = Agent::at(&place)?;
    for (args, kind) in [
        (json!({"targets":["bank.py"],"context":1}), "invalid_argument"),
        (json!({"targets":["bank.py:x"],"context":1}), "invalid_argument"),
        (json!({"targets":[":1"],"context":1}), "invalid_argument"),
        (json!({"targets":["bank.py:0"],"context":1}), "invalid_argument"),
        (json!({"targets":["bank.py:1"],"context":31}), "invalid_argument"),
        (json!({"targets":["bank.py:1"],"context":1,"depth":1}), "invalid_argument"),
        (json!({"targets":vec!["bank.py:1"; 26],"context":1}), "invalid_argument"),
        (json!({"targets":["bank.py:7"],"context":30}), "not_found"),
        (json!({"targets":["bank.py:4294967295"],"context":30}), "not_found"),
        (json!({"targets":["missing.txt:1"],"context":0}), "not_found"),
        (json!({"targets":[".git/HEAD:1"],"context":0}), "not_found"),
        (json!({"targets":["binary.bin:1"],"context":0}), "failed_precondition"),
        (json!({"targets":["invalid.txt:1"],"context":0}), "failed_precondition"),
        (json!({"targets":["large.txt:1"],"context":0}), "failed_precondition"),
    ] {
        let (text, failed) = agent.call("code_expand", &args)?;
        assert!(failed, "{args}");
        assert_eq!(serde_json::from_str::<Value>(&text)?["kind"], kind, "{args}: {text}");
    }
    Ok(())
}
