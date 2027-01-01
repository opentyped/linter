//! Checks run by Stopslop. A task may request a check but cannot supply a command.
use crate::{Check, Group};
use anyhow::{Context as _, Result, bail, ensure};
use error::Error;
use serde::Deserialize as _;
use serde_json::{Value, json};
use snapshots::Repository;
use std::{collections::BTreeSet, path::Path, process::Stdio};

pub(crate) const UNAVAILABLE: &str = "verification_unavailable";

pub(super) fn coverage(
    files: Vec<String>,
    group: &Group,
    check: Check,
    data: &Value,
) -> Result<Value> {
    let supplied = listed_paths(data, check)?;
    let missing = unlisted(files, group, supplied)?;
    if let (Check::Coverage, Some(path)) = (check, missing.first()) {
        let message = format!("{} files missing from coverage, including {path}", missing.len());
        bail!(Error::invalid_argument(message));
    }
    Ok(json!({"check":check, "verified":supplied.len()}))
}

fn listed_paths(data: &Value, check: Check) -> Result<&[Value]> {
    let field = match check {
        Check::Coverage => "files",
        Check::Source => "paths",
        _ => bail!(Error::invalid_argument("expected a source or coverage check")),
    };
    data[field].as_array().map(Vec::as_slice).with_context(|| {
        Error::invalid_argument(format!("expected {field} as a list of repository paths"))
    })
}

fn unlisted(files: Vec<String>, group: &Group, supplied: &[Value]) -> Result<BTreeSet<String>> {
    let globs = group.paths()?;
    let in_scope = |path: &String| group.scope.is_empty() || globs.is_match(path);
    let mut remaining: BTreeSet<_> = files.into_iter().filter(in_scope).collect();
    for path in supplied {
        let path =
            path.as_str().with_context(|| Error::invalid_argument("expected a file path"))?;
        ensure!(
            remaining.remove(path),
            Error::invalid_argument(format!("unknown, repeated or out-of-scope file {path}"))
        );
    }
    Ok(remaining)
}

pub(super) fn architecture(root: &Path) -> Result<Value> {
    let arch = arch::Arch::open(root, &download::Cache::locate()?)?;
    let report = arch::Checks::default().run(&arch, false)?;
    if let Some(first) = report.findings.first() {
        bail!(Error::failed_precondition(format!(
            "architecture check found {} problems, first at {}. {}",
            report.findings.len(),
            first.path,
            first.message
        )));
    }
    Ok(json!({"check":Check::Architecture,"findings":0,"external_rules_skipped":report.unasked}))
}

/// Only adoption can carry findings on unchanged files. Document issues always block.
pub(super) fn compliance(root: &Path, data: &Value, adoption: Option<&[String]>) -> Result<Value> {
    require_resolved(data)?;
    let arch = arch::Arch::open(root, &download::Cache::locate()?)?;
    let report = arch::Checks::default().run(&arch, false)?;
    check_skipped(&data["skipped"], &report.unasked)?;
    let changed = adoption.map(|paths| paths.iter().collect::<BTreeSet<_>>());
    let mut baseline = Vec::with_capacity(report.findings.len());
    for f in &report.findings {
        let unchanged = changed.as_ref().is_some_and(|paths| !paths.contains(&f.path));
        ensure!(
            unchanged && f.document.is_none() && f.rule != "docs",
            Error::failed_precondition(format!("{} in {}. {}", f.rule, f.path, f.message))
        );
        baseline.push((f.rule.as_str(), f.path.as_str(), f.message.as_str()));
    }
    reconcile(baseline, &data["baseline"])?;
    Ok(json!({
        "check":Check::Architecture,
        "findings":report.findings.len(),
        "clean":report.findings.is_empty() && report.unasked.is_empty(),
        "external_rules_skipped":report.unasked
    }))
}

fn require_resolved(data: &Value) -> Result<()> {
    for name in ["violations", "documents", "errors"] {
        ensure!(
            data[name].as_array().is_some_and(Vec::is_empty),
            Error::failed_precondition(format!("resolve outstanding {name} before finishing"))
        );
    }
    Ok(())
}

fn check_skipped(reported: &Value, unasked: &[String]) -> Result<()> {
    let names = BTreeSet::<&str>::deserialize(reported)
        .context(Error::failed_precondition("missing or invalid skipped checks"))?;
    for rule in unasked {
        ensure!(
            names.contains(rule.as_str()),
            Error::failed_precondition(format!(
                "include skipped external rule {rule} in the report"
            ))
        );
    }
    Ok(())
}

type Finding<'a> = (&'a str, &'a str, &'a str);

fn identity(item: &Value) -> Option<Finding<'_>> {
    if item.as_object()?.len() != 3 {
        return None;
    }
    Some((item["rule"].as_str()?, item["path"].as_str()?, item["message"].as_str()?))
}

// Sort borrowed fields so repeated findings count without copying or serializing their messages.
fn reconcile(mut baseline: Vec<Finding<'_>>, reported: &Value) -> Result<()> {
    let count = baseline.len();
    let mismatch = || {
        Error::failed_precondition(format!(
            "report the exact rule, path and message for each of the {count} baseline findings"
        ))
    };
    let items = reported.as_array().filter(|v| v.len() == count).with_context(mismatch)?;
    let mut claimed =
        items.iter().map(identity).collect::<Option<Vec<_>>>().with_context(mismatch)?;
    baseline.sort_unstable();
    claimed.sort_unstable();
    ensure!(baseline == claimed, mismatch());
    Ok(())
}

// Only the launching user selects a program. Parse literal argv without a shell.
fn configured_command(check: Check) -> Result<(&'static str, String)> {
    let key = match check {
        Check::Build => "STOPSLOP_BUILD",
        Check::Tests => "STOPSLOP_TESTS",
        _ => bail!(Error::invalid_argument("expected a build or test check")),
    };
    let configured = std::env::var(key).with_context(|| {
        Error::failed_precondition(format!(
            "no trusted {check:?} command. Set {key} to a JSON argument array in the launching environment"
        ))
        .with_reason(UNAVAILABLE)
    })?;
    Ok((key, configured))
}

fn arguments(key: &str, configured: &str) -> Result<(String, impl Iterator<Item = String>)> {
    let invalid = || Error::invalid_argument(format!("invalid {key} arguments"));
    let args: Vec<String> = serde_json::from_str(configured).with_context(invalid)?;
    ensure!(!args.iter().any(|arg| arg.contains('\0')), invalid());
    let mut flags = args.into_iter();
    let binary = flags
        .next()
        .filter(|s| !s.trim().is_empty())
        .context(Error::invalid_argument("empty verification command"))?;
    Ok((binary, flags))
}

pub(super) fn program(root: &Path, snapshot: &str, check: Check) -> Result<Value> {
    let (key, configured) = configured_command(check)?;
    let (binary, flags) = arguments(key, &configured)?;
    let scratch = Repository::open(root)?.scratch(snapshot)?;
    let mut command = scratch.command(&binary);
    command.args(flags).stdout(Stdio::null()).stderr(Stdio::null());
    let result = command.status().with_context(|| {
        Error::failed_precondition(format!("could not run {key}")).with_reason(UNAVAILABLE)
    })?;
    ensure!(result.success(), Error::failed_precondition(format!("{key} failed ({result})")));
    Ok(json!({"check":check,"program":binary,"exit":result.code()}))
}
