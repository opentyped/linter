//! Run the same boundary change on every language's existing wallet program.

use std::{fs, path::Path};

use anyhow::{Context as _, Result, ensure};
use arch::{Arch, Linter};
use download::Cache;
use host::Trust;
use spec::DigestMap;

fn copy(source: &Path, target: &Path) -> Result<()> {
    fs::create_dir_all(target)?;
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let to = target.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy(&entry.path(), &to)?;
        } else {
            fs::copy(entry.path(), to)?;
        }
    }
    Ok(())
}

#[test]
fn every_language_enforces_the_wallet_boundary() -> Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..").canonicalize()?;
    let cache = Cache::locate()?;
    let programs = root.join("domain/indexing/crates/graph/tests/programs");
    for entry in fs::read_dir(root.join("domain/parsing/languages"))? {
        let definition = entry?.path();
        let name = definition.file_stem().and_then(|s| s.to_str()).context("language name")?;
        let place = Path::new(env!("CARGO_TARGET_TMPDIR")).join("boundaries").join(name);
        if place.exists() {
            fs::remove_dir_all(&place)?;
        }
        copy(&programs.join(name), &place)?;
        git2::Repository::init(&place)?;
        fs::create_dir(place.join("stopslop"))?;
        let prefix = if place.join("src/models").is_dir() { "src/" } else { "" };
        let module = root.join("target/wasm32-wasip2/release/uses.wasm");
        for allowed in [true, false, true] {
            let dependency = if allowed { r#""db""# } else { "" };
            let spec = format!(
                r#"language "{}"
rule "uses" "{}"
layer "db" "{prefix}db" {{ uses }}
layer "models" "{prefix}models" {{ uses {dependency} }}
"#,
                definition.display(),
                module.display()
            );
            fs::write(place.join("stopslop/stopslop.spec"), spec)?;
            let arch = Arch::open(&place, &cache)?;
            arch.save(&arch.pin(&DigestMap::default())?)?;
            let report = Linter::locked(&arch)?.lint(Trust::Programs)?;
            let findings = &report.findings;
            ensure!(findings.is_empty() == allowed, "{name} allowed={allowed}: {findings:?}");
            for finding in findings {
                ensure!(
                    finding.rule == "uses"
                        && finding.path.starts_with(&format!("{prefix}models/"))
                        && finding.line.is_some(),
                    "{name}: {finding:?}"
                );
            }
        }
    }
    Ok(())
}
