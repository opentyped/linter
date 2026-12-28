//! Every rule's `example.txt`: a small repository, and last, in `findings`, what the rule says of it.

use std::{
    fs::{self, Permissions},
    os::unix::fs::PermissionsExt as _,
    path::{Path, PathBuf},
};

use anyhow::{Context as _, Result};
use arch::{Arch, DATABASE, Linter};
use download::Cache;
use git2::Repository;
use host::Trust;
use rusqlite::Connection;
use serde_json::json;
use simple_txtar::{Archive, File};
use spec::{DigestMap, Literal};
use store::docs;

#[test]
fn examples_are_found_wrong() -> Result<()> {
    let cache = Cache::locate()?;
    let mut wrong = Vec::new();
    for rule in rules(Path::new("domain/linting/rules"))? {
        let (place, expected) = apart("examples", &rule).with_context(|| rule.clone())?;
        let arch = Arch::open(&place, &cache)?;
        arch.save(&arch.pin(&DigestMap::default())?)?;
        let found =
            Linter::locked(&arch)?.lint(Trust::Programs).with_context(|| rule.clone())?.findings;
        let found = found.iter().map(|one| {
            let line = one.line.map(|line| format!(":{line}")).unwrap_or_default();
            format!("{}{line}: {}\n", one.path, one.message)
        });
        let found = found.collect::<String>();
        if found != expected {
            wrong.push(format!("{rule}/example.txt\n--- expected\n{expected}--- found\n{found}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    Ok(())
}

#[test]
fn old_rows_neither_hide_nor_add_findings() -> Result<()> {
    let (place, _) = apart("history", "domain/linting/rules/architecture/uses")?;
    let arch = Arch::open(&place, &Cache::locate()?)?;
    arch.save(&arch.pin(&DigestMap::default())?)?;
    let reports = || -> Result<_> {
        let linter = Linter::locked(&arch)?;
        let (_, selected) = linter.inspect(&["uses"])?;
        Ok((linter.check(Trust::Nothing)?.findings, selected.findings))
    };
    let live = reports()?;
    let issue = live.1.iter().find(|f| !f.firm).context("expected a uses violation")?;
    assert!(live.0.contains(issue));
    let history = format!(
        "problems {{\n    uses {} {}\n    uses \"gone.rs\" \"private detail\"\n}}\n",
        Literal(&issue.path),
        Literal(&issue.message)
    );
    let db = Connection::open(place.join(DATABASE))?;
    for path in ["arch/arch.accepted", "stopslop/stopslop.accepted"] {
        for content in [history.as_str(), "malformed {"] {
            db.execute(
                "INSERT OR REPLACE INTO architecture_state(path, content) VALUES(?1, ?2)",
                [path, content],
            )?;
            assert_eq!(reports()?, live);
            let saved: String = db.query_row(
                "SELECT content FROM architecture_state WHERE path = ?1",
                [path],
                |row| row.get(0),
            )?;
            assert_eq!(saved, content);
        }
    }
    Ok(())
}

fn docs_fixture(under: &str) -> Result<(PathBuf, Arch, Connection)> {
    let (place, _) = apart(under, "domain/linting/rules/code/slim")?;
    let arch = Arch::open(&place, &Cache::locate()?)?;
    arch.save(&arch.pin(&DigestMap::default())?)?;
    let mut db = Connection::open(place.join(DATABASE))?;
    let tx = db.transaction()?;
    docs::seed_in(&tx)?;
    tx.commit()?;
    Ok((place, arch, db))
}

#[test]
fn stale_document_findings() -> Result<()> {
    let (place, arch, _) = docs_fixture("docs")?;
    let linter = Linter::locked(&arch)?;
    let lint = || linter.lint(Trust::Nothing);
    let ordinary = serde_json::to_value(lint()?)?;
    assert_eq!(ordinary["findings"][0]["rule"], "slim");
    assert!(ordinary["findings"][0].get("document").is_none());

    fs::write(place.join("nodes.txt"), "A")?;
    fs::write(place.join("edges.txt"), "A -> A")?;
    let mut doc = json!({
        "id": "graph/concepts", "template": "process", "files": ["nodes.txt", "edges.txt"],
        "body": "# Graph\n## Steps\nRead nodes and edges.\n## Checks\nVerify links."
    });
    docs::save(&place, serde_json::from_value(doc.clone())?)?;
    fs::write(place.join("nodes.txt"), "B")?;
    fs::remove_file(place.join("edges.txt"))?;

    let mut expected = ordinary.clone();
    let findings = expected["findings"].as_array_mut().context("missing findings")?;
    for path in ["edges.txt", "nodes.txt"] {
        findings.push(json!({
            "path": path, "line": null, "rule": "docs", "spec": 0, "firm": true,
            "document": "graph/concepts",
            "message": "Document 'graph/concepts' needs review because this file changed or was deleted.",
            "hint": "Review the changes and save the document in Docs."
        }));
    }
    assert_eq!(serde_json::to_value(lint()?)?, expected);

    let latest = docs::read(&place, Some("graph/concepts"), None, None, None)?;
    doc["revision"] = latest["revision"].clone();
    doc["files"] = json!(["nodes.txt"]);
    doc["body"] = json!("# Graph\n## Steps\nRead nodes.\n## Checks\nVerify node B.");
    docs::save(&place, serde_json::from_value(doc)?)?;
    assert_eq!(serde_json::to_value(lint()?)?, ordinary);
    Ok(())
}

#[test]
fn stale_template_alone_reports_the_document() -> Result<()> {
    let (place, arch, db) = docs_fixture("docs-template")?;
    fs::write(place.join("src/lib.rs"), "pub struct Byte(pub u8);\n")?;
    let linter = Linter::locked(&arch)?;
    let lint = || linter.lint(Trust::Nothing);
    let ordinary = lint()?.findings;
    let id = "app/concepts";
    let mut doc = json!({
        "id": id, "template": "concepts", "files": ["src/lib.rs"],
        "body": "# App\n## Entities\n| Entity | Definition | Parts |\n\
                 | --- | --- | --- |\n| `Byte` | One unsigned octet. | — |"
    });
    docs::save(&place, serde_json::from_value(doc.clone())?)?;
    db.execute(
        "UPDATE docs_documents SET body = replace(body, 'One unsigned octet.', '') WHERE id = ?1",
        [id],
    )?;

    let mut findings = lint()?.findings;
    let finding = findings.pop().context("missing template finding")?;
    assert_eq!(findings, ordinary);
    assert_eq!(finding.rule, "docs");
    assert_eq!(finding.document.as_deref(), Some(id));
    assert!(finding.firm);
    assert_eq!(finding.path, DATABASE);
    assert_eq!(finding.line, None);
    assert!(finding.message.contains("definition"));

    doc["revision"] = docs::read(&place, Some(id), None, None, None)?["revision"].clone();
    docs::save(&place, serde_json::from_value(doc)?)?;
    assert_eq!(lint()?.findings, ordinary);
    Ok(())
}

#[test]
fn slim_names_only_failures_and_accepts_the_exact_threshold() -> Result<()> {
    let (place, _) = apart("boundary", "domain/linting/rules/code/slim")?;
    let arch = Arch::open(&place, &Cache::locate()?)?;
    arch.save(&arch.pin(&DigestMap::default())?)?;
    let check = || Linter::locked(&arch)?.lint(Trust::Nothing);
    let report = check()?;
    let failure = report.findings.first().context("2 of 4 should fail a 60% minimum")?;
    let hint = failure.hint.as_deref().context("missing counts")?;
    assert!(hint.contains("2/4 pass, 3 required"), "{hint}");
    assert!(hint.contains("`lead`") && hint.contains("`more`"), "{hint}");
    assert!(!hint.contains("`one`") && !hint.contains("`two`"), "{hint}");

    fs::write(place.join("src/extra.rs"), "pub fn extra() {}\n")?;
    assert!(check()?.findings.is_empty(), "3 of 5 must pass a 60% minimum");
    Ok(())
}

/// What runs programs can be left out: that is said, and nothing is concluded from it.
#[test]
fn what_runs_programs_can_be_left_out() -> Result<()> {
    let cache = Cache::locate()?;
    for rule in rules(Path::new("domain/linting/rules/tool"))? {
        let (place, _) = apart("unasked", &rule)?;
        let arch = Arch::open(&place, &cache)?;
        arch.save(&arch.pin(&DigestMap::default())?)?;
        let found = Linter::locked(&arch)?.lint(Trust::Nothing)?;
        let name = rule.rsplit('/').next().unwrap_or_default();
        assert_eq!(found.unasked, [name]);
        assert!(found.findings.iter().all(|one| one.rule != name && one.rule != "allow"), "{rule}");
    }
    Ok(())
}

/// Who adds a rule has what it says of itself, and nothing else, to write its line by.
#[test]
fn each_says_how_it_is_used() -> Result<()> {
    let engine = wasm::runtime::start()?;
    for rule in rules(Path::new("domain/linting/rules"))? {
        let name = rule.rsplit('/').next().unwrap_or_default();
        let wasm = root().join(format!("target/wasm32-wasip2/release/{name}.wasm"));
        let about = host::describe(&engine, &fs::read(wasm)?).with_context(|| rule.clone())?;
        assert!(about.starts_with(&format!("`{name}`: ")), "{rule} does not start with its name");
        assert!(about.contains("```kdl\n"), "{rule} does not say how a spec says it");
    }
    Ok(())
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..")
}

/// Every rule in `directory` or below it, by its path from the root: what has a manifest.
fn rules(directory: &Path) -> Result<Vec<String>> {
    let mut found = Vec::new();
    for entry in fs::read_dir(root().join(directory))? {
        let path = directory.join(entry?.file_name());
        if root().join(&path).join("Cargo.toml").is_file() {
            found.push(path.display().to_string());
        } else {
            found.extend(rules(&path)?);
        }
    }
    Ok(found)
}

/// The example of `rule`, in `under` for one test alone, as a Git repository of its own, in which nothing is tracked yet; and what
/// is to be found in it.
fn apart(under: &str, rule: &str) -> Result<(PathBuf, String)> {
    let place = Path::new(env!("CARGO_TARGET_TMPDIR")).join(under).join(rule);
    if place.exists() {
        fs::remove_dir_all(&place)?;
    }
    let example = fs::read_to_string(root().join(rule).join("example.txt"))?;
    let files = Archive::from(example);
    let expected = files.get("findings").context("it has no findings")?.content.clone();
    for File { name: path, content: text } in files.into_iter().filter(|it| it.name != "findings") {
        let full = place.join(&path);
        fs::create_dir_all(full.parent().context("it has no directory")?)?;
        let text = if path == "stopslop/stopslop.spec" { named(&text)? } else { text };
        fs::write(&full, &text)?;
        // A program of its own stands for the one that is installed.
        if text.starts_with("#!") {
            fs::set_permissions(&full, Permissions::from_mode(0o755))?;
        }
    }
    Repository::init(&place)?;
    // The lock a test writes is no file of the example.
    fs::write(place.join(".git/info/exclude"), "/stopslop/stopslop.db\n")?;
    Ok((place, expected))
}

/// `spec`, where languages and rules are called by their names alone, with where each is.
fn named(spec: &str) -> Result<String> {
    let root = root().canonicalize()?;
    let root = root.display();
    let line = |line: &str| match line.split('"').collect::<Vec<_>>().as_slice() {
        ["language ", name, _] => {
            format!("language \"{root}/domain/parsing/languages/{name}.toml\"")
        }
        ["rule ", name, rest @ ..] => {
            let rest = rest.join("\"");
            format!("rule \"{name}\" \"{root}/target/wasm32-wasip2/release/{name}.wasm\"{rest}")
        }
        _ => line.to_owned(),
    };
    Ok(spec.lines().map(line).collect::<Vec<_>>().join("\n") + "\n")
}
