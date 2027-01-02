//! Depth controls source visibility. Continuation offsets must not lose or repeat results.
#[path = "context.rs"]
mod context;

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
    write(place.join("shop.py"), "from bank import charge\n\ndef pay(): return charge(1)\n")?;
    write(place.join("gateway.py"), "def maybe(gateway): return gateway.charge(0)\n")?;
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
    let mut client = super::Client::at(&place)?;
    let brief = client.reply("code_expand", &expand(0))?;
    assert!(brief.contains(selected) && brief.contains("shop.py:3"), "{brief}");
    assert!(!brief.contains("gateway.py"), "{brief}");
    let offset = brief
        .split_once("offset=")
        .and_then(|(_, tail)| tail.split(|c: char| !c.is_ascii_digit()).next())
        .context("missing continuation for possible callers")?
        .parse::<u64>()?;
    let next = json!({"targets":["bank.py:7"],"details":true,"offset":offset});
    let related = client.reply("code_expand", &next)?;
    assert!(related.contains("gateway.py:1") && !related.contains("shop.py:3"), "{related}");
    Ok(())
}

#[test]
fn search_pages_cover_each_matching_target_once() -> Result<()> {
    let place = made("search-pages")?;
    for name in ["cash", "credit"] {
        write(place.join(format!("{name}.py")), "def save(amount):\n    return amount\n")?;
    }
    let mut agent = Agent::at(&place)?;
    let mut saved = search_pages(&mut agent, json!({"query":"save"}), &[1], 3)?;
    saved.sort();
    assert_eq!(saved, ["bank.py:1", "cash.py:1", "credit.py:1"]);

    // The last partial name match also mentions the query in its body. It used to
    // jump ahead of the offset when the name lookup grew beyond 64 candidates.
    let mut source = String::new();
    for i in 0..65 {
        let value = if i == 64 { "'nebula nebula nebula'" } else { "amount" };
        writeln!(source, "def nebula_{i:03}(amount):\n    return {value}\n")?;
    }
    write(place.join("operations.py"), source)?;
    let args = json!({"query":"nebula", "within":"operations.py"});
    let mut ordered = search_pages(&mut agent, args.clone(), &[100], 65)?;
    assert_eq!(ordered.first().context("missing best match")?, "operations.py:193");
    for limits in [&[20][..], &[7, 19, 3, 60]] {
        assert_eq!(search_pages(&mut agent, args.clone(), limits, 65)?, ordered, "{limits:?}");
    }
    let mut expected: Vec<_> = (0..65).map(|i| format!("operations.py:{}", 3 * i + 1)).collect();
    expected.sort();
    ordered.sort();
    assert_eq!(ordered, expected);

    write(place.join("notes.txt"), "zz_9\n".repeat(100_002))?;
    let mut args = json!({"query":"zz_9","within":"notes.txt","offset":99_999,"limit":1});
    let next = agent.reply("code_search", &args)?;
    assert_eq!(next["next"], 100_000);
    args["offset"] = next["next"].clone();
    let last = agent.reply("code_search", &args)?;
    assert!(last.get("next").is_none() && last["notice"].is_string(), "{last}");
    Ok(())
}

fn search_pages(
    agent: &mut Agent,
    mut args: Value,
    limits: &[usize],
    total: usize,
) -> Result<Vec<String>> {
    let mut found = Vec::new();
    for &limit in limits.iter().cycle() {
        args["limit"] = json!(limit);
        let page = agent.reply("code_search", &args)?;
        assert_eq!(page["files"].as_array().context("no files")?.len(), 1);
        let items = page["files"][0]["items"].as_array().context("no items")?;
        assert!((1..=limit).contains(&items.len()), "{page}");
        assert!(items.iter().all(|item| item["role"] == "match"), "{page}");
        assert!(page.get("notice").is_none(), "{page}");
        found.extend(targets(&page)?.into_iter().map(str::to_owned));
        assert!(found.len() <= total);
        if found.len() == total {
            assert!(page.get("next").is_none(), "{page}");
            break;
        }
        assert_eq!(page["next"], found.len(), "{page}");
        args["offset"] = page["next"].clone();
    }
    Ok(found)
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
    for query in [
        "entrypoint",
        "entry point",
        "entry-point",
        "EntryPoint",
        "entry_point",
        "where does the application start",
    ] {
        let result = agent.reply("code_search", &json!({"query":query,"limit":2}))?;
        let mut targets = targets(&result)?;
        targets.sort_unstable();
        assert_eq!(targets, ["client/main.rs:1", "server/main.rs:1"], "{query}: {result}");
    }
    write(
        place.join("ops.py"),
        "def load_startup_config(): pass\ndef load_entrypoint_token(): pass\ndef load_server_start(): pass\n",
    )?;
    for (query, expected) in [
        ("startup_config", "ops.py:1"),
        ("entrypoint_token", "ops.py:2"),
        ("server_start", "ops.py:3"),
    ] {
        let result = agent.reply("code_search", &json!({"query":query,"limit":1}))?;
        assert_eq!(targets(&result)?, [expected], "{query}: {result}");
    }
    let named = agent.reply("code_search", &json!({"query":"server entrypoint"}))?;
    assert_eq!(targets(&named)?.first(), Some(&"server/main.rs:1"));
    let scoped = agent.reply("code_search", &json!({"query":"entrypoint","within":"client"}))?;
    assert_eq!(targets(&scoped)?, ["client/main.rs:1"]);
    let qualified = agent.reply("code_search", &json!({"query":"Level::Entrypoint"}))?;
    assert_eq!(targets(&qualified)?, ["level.rs:2"]);
    Ok(())
}

#[test]
fn scoped_search_selects_the_right_method_on_a_shared_line() -> Result<()> {
    let place = made("scoped-methods")?;
    let src = place.join("src");
    std::fs::create_dir_all(&src)?;
    let code = "class Overseas { public m() { return 1; } tax() {} } class Local { m() {} }";
    write(src.join("fees.ts"), format!("{code}\n// zz_9\n"))?;
    write(place.join("src.py"), "class Overseas:\n    def m(self): return 3\n# zz_9\n")?;
    let mut agent = Agent::at(&src)?;
    let search = "code_search";
    let both = agent.reply(search, &json!({"query":"Overseas.m"}))?;
    assert_eq!(targets(&both)?.len(), 2, "{both}");
    let target = "src/fees.ts:Overseas.m";
    for scope in ["src", "src/fees.ts", "./src//fees.ts", "src/../src/./"] {
        let hits = agent.reply(search, &json!({"query":"Overseas.m", "within":scope}))?;
        let selected = targets(&hits)?;
        assert_eq!(selected, [target], "{scope}: {hits}");
        assert_eq!(item(&hits, "match")?["label"], "pub method Overseas.m()");
        let page = agent.reply("code_expand", &json!({"targets":selected}))?;
        let found = item(&page, "selected")?;
        assert_eq!(found["label"], "pub method Overseas.m()");
        assert_eq!(found["target"], selected[0]);
        let text = agent.reply(search, &json!({"query":"zz_9", "within":scope}))?;
        assert_eq!(targets(&text)?, ["src/fees.ts:2"], "{scope}: {text}");
    }
    agent.refused(search, &json!({"query":"zz_9","within":"../"}), "invalid_argument")?;
    let outline = agent.reply("code_outline", &json!({"targets":["src/fees.ts:Overseas"]}))?;
    assert_eq!(targets(&outline)?, ["src/fees.ts:Overseas", target, "src/fees.ts:Overseas.tax"]);
    let args = json!({"targets":[target],"depth":0});
    assert_eq!(targets(&agent.reply("code_outline", &args)?)?, [target]);
    Ok(())
}

#[test]
fn outline_follows_the_selected_type_into_its_impl() -> Result<()> {
    let place = super::empty_repository("separate-impls")?;
    write(
        place.join("types.rs"),
        "struct A; struct B;\nimpl A { fn f(&self) { fn local() {} local(); } } impl B { fn f(&self) {} }\n",
    )?;
    let mut agent = Agent::at(&place)?;
    let args = json!({"targets":["types.rs:A"],"depth":1});
    assert_eq!(targets(&agent.reply("code_outline", &args)?)?, ["types.rs:A", "types.rs:A.f"]);
    let args = json!({"targets":["types.rs:A"],"depth":2});
    assert_eq!(
        targets(&agent.reply("code_outline", &args)?)?,
        ["types.rs:A", "types.rs:A.f", "types.rs:A.f.local"]
    );
    Ok(())
}

#[test]
fn outline_keeps_nested_fields_when_the_receiver_and_method_are_filtered_out() -> Result<()> {
    let place = super::empty_repository("receiver-fields")?;
    write(
        place.join("fees.go"),
        "package fees\ntype A struct{}\nfunc (a A) f() { type Local struct { count int }; _ = Local{} }\n",
    )?;
    let mut agent = Agent::at(&place)?;
    let args = json!({"targets":["fees.go:A"],"kind":"field"});
    assert_eq!(targets(&agent.reply("code_outline", &args)?)?, ["fees.go:A.f.Local.count"]);
    Ok(())
}

#[test]
fn impact_keeps_callers_that_begin_on_the_selected_line() -> Result<()> {
    let place = super::empty_repository("inline-callers")?;
    let file = place.join("fees.ts");
    let fee = "export function fee() { return 1; }";
    let pay = "export function pay() { return fee(); }";
    let checkout = "export function checkout() { return pay(); }";
    write(&file, format!("{fee} {pay} {checkout}\n"))?;
    let mut agent = Agent::at(&place)?;
    let line = json!({"targets":["fees.ts:1"]});
    agent.refused("code_impact", &line, "fees.ts:pay")?;
    let (message, failed) = agent.call("code_expand", &line)?;
    assert!(failed && message.contains("invalid_argument"), "{message}");
    let hits = agent.reply("code_search", &json!({"query":"fees.ts:1"}))?;
    let choices = targets(&hits)?;
    assert_eq!(choices, ["fees.ts:fee", "fees.ts:pay", "fees.ts:checkout"]);
    assert!(choices.iter().all(|target| message.contains(target)), "{message}");
    let context = agent.reply("code_expand", &json!({"targets":["fees.ts:1"],"context":0}))?;
    assert_eq!(item(&context, "selected")?["source"], format!("{fee} {pay} {checkout}"));
    let args = json!({"targets":[choices[0]],"depth":1});
    let expanded = agent.reply("code_expand", &args)?;
    assert_eq!(item(&expanded, "selected")?["target"], choices[0]);
    assert_eq!(item(&expanded, "consumer")?["target"], "fees.ts:pay");
    assert_eq!(targets(&agent.reply("code_impact", &args)?)?, ["fees.ts:pay"]);
    let args = json!({"targets":["fees.ts:fee"],"depth":2});
    assert_eq!(targets(&agent.reply("code_impact", &args)?)?, ["fees.ts:pay", "fees.ts:checkout"]);
    write(file, format!("{fee}\n{pay}\n{checkout}\n"))?;
    assert_eq!(targets(&agent.reply("code_impact", &line)?)?, ["fees.ts:2", "fees.ts:3"]);
    Ok(())
}

#[test]
fn accessor_targets_round_trip_without_changing_their_labels() -> Result<()> {
    let place = super::empty_repository("inline-accessors")?;
    let file = place.join("ledger.ts");
    let get = "get amount() { return 1; }";
    let set = "set amount(n: number) {}";
    write(&file, format!("class Ledger {{ {get} {set} }}\n"))?;
    let mut agent = Agent::at(&place)?;
    let query = json!({"query":"Ledger.amount"});
    let search = agent.reply("code_search", &query)?;
    let hits = targets(&search)?;
    assert_eq!(hits, ["ledger.ts:Ledger.amount#1", "ledger.ts:Ledger.amount#2"]);
    for (target, signature) in hits.iter().zip(["Ledger.amount()", "Ledger.amount(n: number)"]) {
        let args = json!({"targets":[target]});
        let page = agent.reply("code_expand", &args)?;
        let selected = item(&page, "selected")?;
        assert_eq!(selected["target"], *target);
        assert!(selected["label"].as_str().is_some_and(|s| s.contains(signature)), "{page}");
        assert_eq!(targets(&agent.reply("code_outline", &args)?)?, [*target]);
        let impact = agent.reply("code_impact", &args)?;
        assert!(targets(&impact)?.is_empty(), "{target} returned {impact}");
        let exact = agent.reply("code_search", &json!({"query":target}))?;
        assert_eq!(targets(&exact)?, [*target]);
    }
    write(file, format!("class Ledger {{\n{get}\n{set}\n}}\n"))?;
    assert_eq!(targets(&agent.reply("code_search", &query)?)?, ["ledger.ts:2", "ledger.ts:3"]);
    Ok(())
}

#[test]
fn quoted_method_targets_preserve_punctuation_and_accessor_identity() -> Result<()> {
    let place = super::empty_repository("quoted-targets")?;
    let code =
        r#"class C { "x.y"(){} get "x:y"(){return 1} set "x:y"(v){} "x::y"(){} "x%3Ay"(){} }"#;
    write(place.join("fees.js"), code)?;
    let mut agent = Agent::at(&place)?;
    let args = json!({"targets":["fees.js:C"],"kind":"method","depth":1});
    let page = agent.reply("code_outline", &args)?;
    let hits = targets(&page)?;
    assert_eq!(hits.len(), 5, "{page}");
    let names = [r#""x.y"()"#, r#""x:y"()"#, r#""x:y"(v)"#, r#""x::y"()"#, r#""x%3Ay"()"#];
    for (target, name) in hits.into_iter().zip(names) {
        let args = json!({"targets":[target]});
        let expanded = agent.reply("code_expand", &args)?;
        let selected = item(&expanded, "selected")?;
        assert_eq!(selected["target"], target);
        assert!(selected["label"].as_str().is_some_and(|s| s.contains(name)), "{expanded}");
        let exact = agent.reply("code_search", &json!({"query":target}))?;
        assert_eq!(targets(&exact)?, [target]);
        assert_eq!(targets(&agent.reply("code_outline", &args)?)?, [target]);
        agent.reply("code_impact", &args)?;
    }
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
fn ignored_markers_refresh_indexed_files_and_callers() -> Result<()> {
    let place = made("installation-markers")?;
    write(place.join(".gitignore"), "pyvenv.cfg\nignored.txt\n")?;
    for directory in ["library/a", "library/b"] {
        let folder = place.join(directory);
        std::fs::create_dir_all(&folder)?;
        write(folder.join("fee.py"), "from bank import save\n\ndef amount(): return save(1)\n")?;
        write(folder.join("notes.txt"), "example\n")?;
    }
    let mut agent = Agent::at(&place)?;
    let args = json!({"targets":["library"],"kind":"file","depth":2});
    let mut check = |visible: &[&str]| -> Result<()> {
        let files = agent.reply("code_outline", &args)?;
        let search = agent.reply("code_search", &json!({"query":"amount","within":"library"}))?;
        let impact = agent.reply("code_impact", &json!({"targets":["bank.py:1"]}))?;
        for dir in ["a", "b"] {
            let present = visible.contains(&dir);
            let target = format!("library/{dir}/fee.py:3");
            let note = format!("library/{dir}/notes.txt");
            assert_eq!(targets(&files)?.contains(&note.as_str()), present, "{files}");
            assert_eq!(targets(&search)?.contains(&target.as_str()), present, "{search}");
            assert_eq!(targets(&impact)?.contains(&target.as_str()), present, "{impact}");
        }
        Ok(())
    };
    let [first, second] = ["a", "b"].map(|dir| place.join(format!("library/{dir}/pyvenv.cfg")));
    check(&["a", "b"])?;
    write(&first, "")?;
    check(&["b"])?;
    write(&first, "new contents")?;
    write(place.join("library/b/ignored.txt"), "")?;
    check(&["b"])?;
    std::fs::rename(first, &second)?;
    check(&["a"])?;
    std::fs::remove_file(second)?;
    check(&["a", "b"])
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
    let mut agent = Agent::anywhere()?;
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
    let mut agent = Agent::anywhere()?;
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
    let journal = place.join(".stopslop/local/stopslop.db-journal");
    std::os::unix::fs::symlink(place.join(".git/private-target"), &journal)?;
    // Versioned documents remain readable without opening SQLite.
    assert_eq!(agent.reply("docs_read", &json!({}))?["documents"], json!([]));
    for (name, input) in [("code_outline", &args), ("workflow_status", &json!({}))] {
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
#[ignore = "requires the optional embedding model installed with stopslop search init"]
fn search_observes_model_eviction_and_restoration() -> Result<()> {
    use std::{
        fs::{create_dir_all, remove_file},
        os::unix::fs::symlink,
        process::Command,
    };
    let place = made("model-eviction")?;
    let cache = place.join(".git/cache");
    let local = cache.join("opentyped/stopslop");
    create_dir_all(&local)?;
    let blobs = download::Cache::locate()?.directory().join("content-v2");
    let link = local.join("content-v2");
    symlink(&blobs, &link)?;
    let mut agent = super::Client::start(
        Command::new(env!("CARGO_BIN_EXE_mcp")).arg("-C").arg(&place).env("XDG_CACHE_HOME", &cache),
    )?;
    let args = json!({"query":"calculate billing cost"});
    let first = agent.reply("code_search", &args)?;
    assert!(first.contains("bank.py"), "{first}");
    remove_file(&link)?;
    let offline = agent.reply("code_search", &args)?;
    assert!(offline.contains("No matches.") && !offline.contains("bank.py"), "{offline}");
    assert!(!link.exists());
    symlink(&blobs, &link)?;
    assert_eq!(agent.reply("code_search", &args)?, first);
    Ok(())
}
