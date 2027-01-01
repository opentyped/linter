//! Dependency edges and rule findings as seen by an MCP client.
use super::{Agent, empty_repository, made};
use anyhow::Result;
use arch::{Arch, catalog::Catalog};
use download::Cache;
use serde_json::{Value, json};
use std::{
    fs::{create_dir_all, write},
    path::{Path, PathBuf},
};

const TOOL: &str = "arch_dependencies";
const WALLET: &str = "models/wallet.py";
const ALLOWED: &str = "from db.conn import Conn\n";

fn project(name: &str) -> Result<PathBuf> {
    let place = empty_repository(name)?;
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize()?;
    let root = root.display();
    let spec = format!(
        r#"language "{root}/domain/parsing/languages/python.toml"
rule "uses" "{root}/target/wasm32-wasip2/release/uses.wasm"
layer "db" "db" {{ uses }}
layer "rates" "rates" {{ uses }}
layer "models" "models" {{ uses "db" }}
layer "reports" "reports" {{ uses "rates" }}
"#
    );
    write(place.join(".stopslop/stopslop.spec"), spec)?;
    lock(&place)?;
    for dir in ["db", "rates", "models", "reports"] {
        create_dir_all(place.join(dir))?;
    }
    write(place.join("db/conn.py"), "class Conn:\n    pass\n")?;
    write(place.join("rates/tax.py"), "class Tax:\n    pass\n")?;
    write(place.join(WALLET), ALLOWED)?;
    write(place.join("reports/annual.py"), "from rates.tax import Tax\n")?;
    Ok(place)
}

fn graph(agent: &mut Agent, args: &Value) -> Result<String> {
    let (text, failed) = agent.call(TOOL, args)?;
    assert!(!failed, "{text}");
    Ok(text)
}

#[test]
fn directory_and_file_filters_exclude_unrelated_edges() -> Result<()> {
    let mut agent = Agent::at(&project("dependencies-filter")?)?;
    let all = graph(&mut agent, &json!({}))?;
    assert!(all.contains("models -> db"), "{all}");
    assert!(all.contains("reports -> rates"), "{all}");
    assert!(all.contains("1 unclassified models"), "{all}");
    assert!(all.contains("0 unclassified db"), "{all}");
    for path in ["models", WALLET, "db", "db/conn.py"] {
        let selected = graph(&mut agent, &json!({"path":path}))?;
        assert!(selected.contains("models -> db"), "{path}: {selected}");
        assert!(!selected.contains("reports -> rates"), "{path}: {selected}");
    }
    let (error, failed) = agent.call(TOOL, &json!({"path":"../"}))?;
    assert!(failed && !error.is_empty(), "{error}");
    Ok(())
}

#[test]
fn a_forbidden_import_reports_its_line_until_fixed() -> Result<()> {
    let place = project("dependencies-uses")?;
    write(place.join(".stopslop/stopslop.accepted"), "malformed {")?;
    let mut agent = Agent::at(&place)?;
    let args = json!({"path":WALLET});
    let source = place.join(WALLET);
    write(&source, format!("{ALLOWED}from rates.tax import Tax\n"))?;
    let broken = graph(&mut agent, &args)?;
    assert!(broken.starts_with("Dependency findings: 1 open, 0 excepted\n"), "{broken}");
    assert!(broken.contains("models -> rates"), "{broken}");
    let (check, failed) = agent.call("arch_check", &json!({"paths":[WALLET]}))?;
    assert!(!failed && check.contains("wallet.py:2:"), "{check}");
    assert!(check.contains(" findings, 0 excepted"), "{check}");
    let violation = |line: &str| line.contains("uses") && line.contains("wallet.py:2");
    assert!(broken.lines().any(violation), "{broken}");
    let incoming = graph(&mut agent, &json!({"path":"rates/tax.py"}))?;
    assert!(incoming.lines().any(violation), "{incoming}");
    let unrelated = graph(&mut agent, &json!({"path":"reports"}))?;
    assert!(!unrelated.contains("wallet.py:2"), "{unrelated}");

    write(&source, "from db.conn import Conn; from rates.tax import Tax\n")?;
    let allowed = graph(&mut agent, &json!({"path":"db/conn.py"}))?;
    assert!(allowed.contains("models/wallet.py:1 -> db/conn.py"), "{allowed}");
    assert!(allowed.starts_with("Dependency findings: 0 open, 0 excepted\n"), "{allowed}");
    let forbidden = graph(&mut agent, &json!({"path":"rates/tax.py"}))?;
    assert!(forbidden.contains("wallet.py:1: `models` uses `rates`"), "{forbidden}");

    write(source, ALLOWED)?;
    let fixed = graph(&mut agent, &args)?;
    assert!(fixed.starts_with("Dependency findings: 0 open, 0 excepted\n"), "{fixed}");
    assert!(fixed.contains("models -> db"), "{fixed}");
    assert!(!fixed.contains("models -> rates"), "{fixed}");
    assert!(!fixed.contains("wallet.py:2"), "{fixed}");
    Ok(())
}

#[test]
fn one_group_keeps_every_rejected_import_and_its_waiver() -> Result<()> {
    let place = project("grouped-imports")?;
    let mut agent = Agent::at(&place)?;
    write(place.join("rates/vat.py"), "class Vat:\n    pass\n")?;
    write(place.join("rates/other.py"), "class Other:\n    pass\n")?;
    let imports = "from rates.tax import Tax\nfrom rates.vat import Vat\n";
    for (prefix, expected) in [
        ("", "1 open, 0 excepted"),
        ("# stopslop:allow uses -- transitional import\n", "0 open, 1 excepted"),
    ] {
        write(place.join(WALLET), format!("{prefix}{imports}"))?;
        for path in [WALLET, "rates", "rates/tax.py", "rates/vat.py"] {
            let text = graph(&mut agent, &json!({ "path": path }))?;
            assert!(
                text.starts_with(&format!("Dependency findings: {expected}\n")),
                "{path}: {text}"
            );
        }
        let other = graph(&mut agent, &json!({ "path": "rates/other.py" }))?;
        assert!(other.starts_with("Dependency findings: 0 open, 0 excepted\n"), "{other}");
    }
    Ok(())
}

#[test]
fn dependencies_require_an_architecture_spec() -> Result<()> {
    let mut agent = Agent::at(&empty_repository("dependencies-no-spec")?)?;
    agent.refused(TOOL, &json!({}), "stopslop.spec")
}

#[test]
fn dependencies_require_a_locked_spec() -> Result<()> {
    let mut agent = Agent::at(&made("dependencies-unlocked")?)?;
    agent.refused(TOOL, &json!({}), "stopslop lock")
}

pub(super) fn lock(place: &Path) -> Result<()> {
    let arch = Arch::open(place, &Cache::locate()?)?;
    let known = Catalog::own()?.as_ref().map(Catalog::digests).unwrap_or_default();
    arch.save(&arch.pin(&known)?)?;
    Ok(())
}

#[test]
fn later_sibling_is_reported_at_the_uses_line() -> Result<()> {
    let place = project("dependencies-order")?;
    let spec = place.join(".stopslop/stopslop.spec");
    let text = std::fs::read_to_string(&spec)?;
    write(spec, text.replace(r#"uses "db""#, r#"uses "reports""#))?;
    lock(&place)?;
    let mut agent = Agent::at(&place)?;
    let (message, failed) = agent.call(TOOL, &json!({}))?;
    assert!(
        failed && message.contains("stopslop.spec:5") && message.contains("written after"),
        "{message}"
    );
    Ok(())
}

#[test]
fn missing_spec_points_to_the_setup_run_even_after_other_work_started() -> Result<()> {
    let mut agent = Agent::at(&empty_repository("setup-resume")?)?;
    agent.refused(TOOL, &json!({}), "workflow_start")?;
    let setup =
        agent.reply("workflow_start", &json!({"name":"start_existing","request":"Adopt"}))?;
    agent.reply("workflow_start", &json!({"name":"design","request":"Other work"}))?;
    let (text, failed) = agent.call("arch_check", &json!({}))?;
    assert!(failed, "{text}");
    let error: Value = serde_json::from_str(&text)?;
    assert_eq!(error["kind"], "not_found");
    assert_eq!(error["reason"], "missing_spec");
    assert_eq!(error["details"]["metadata"]["run"], setup["id"].to_string());
    assert!(text.contains("workflow_status"), "{text}");
    Ok(())
}
