//! Checks run by Stopslop. A task may request a check but cannot supply a command.
use crate::{Check, Group};
use anyhow::{Context as _, Result, bail, ensure};
use error::Error;
use serde::Deserialize as _;
use serde_json::{Value, json};
use snapshots::Repository;
use std::{
    collections::{BTreeSet, VecDeque},
    path::Path,
    process::Stdio,
};

pub(crate) const UNAVAILABLE: &str = "verification_unavailable";

pub(super) fn coverage(
    files: Vec<String>,
    group: &Group,
    check: Check,
    data: &Value,
) -> Result<Value> {
    let supplied = paths(check, data)?;
    let in_scope = group.matcher()?;
    let mut missing: BTreeSet<_> = files.into_iter().filter(|p| in_scope(p)).collect();
    check_paths(&supplied, &mut missing)?;
    if let (Check::Coverage, Some(path)) = (check, missing.first()) {
        let message = format!("{} files missing from coverage, including {path}", missing.len());
        bail!(Error::invalid_argument(message));
    }
    Ok(json!({"check":check, "verified":supplied.len()}))
}

fn check_paths(supplied: &[&str], missing: &mut BTreeSet<String>) -> Result<()> {
    for &path in supplied {
        ensure!(
            missing.remove(path),
            Error::invalid_argument(format!("unknown, repeated or out-of-scope file {path}"))
        );
    }
    Ok(())
}

// Read either a simple path list, the flat list in older tasks, or the inventory's owner rows.
pub(super) fn paths(check: Check, data: &Value) -> Result<Vec<&str>> {
    let field = check
        .path_field()
        .context(Error::invalid_argument("expected a source or coverage check"))?;
    if check == Check::Coverage
        && data.get(field).is_none()
        && let Some(owners) = data.get("owners").and_then(Value::as_array)
    {
        let mut files = Vec::new();
        for row in owners {
            files.extend(Vec::<&str>::deserialize(&row["paths"])?);
        }
        return Ok(files);
    }
    Vec::deserialize(data.get(field).unwrap_or(data)).with_context(|| {
        Error::invalid_argument(format!("expected {field} as a list of repository paths"))
    })
}

/// Keep findings from unchanged files only during adoption. Document issues always block.
/// Older saved runs still require the submitted report to match the check.
pub(super) fn architecture(
    root: &Path,
    adoption: Option<&[String]>,
    legacy: Option<&Value>,
) -> Result<Value> {
    let arch = arch::Arch::open(root, &download::Cache::locate()?)?;
    let report = arch::Checks::default().run(&arch, false)?;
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
    if let Some(data) = legacy {
        verify_legacy_report(data, &mut baseline, &report.unasked)?;
    }
    Ok(architecture_result(baseline, &report.unasked))
}

fn verify_legacy_report(
    data: &Value,
    baseline: &mut [Finding<'_>],
    skipped: &[String],
) -> Result<()> {
    require_resolved(data)?;
    check_skipped(&data["skipped"], skipped)?;
    reconcile(baseline, &data["baseline"])
}

fn architecture_result(baseline: Vec<Finding<'_>>, skipped: &[String]) -> Value {
    let mut check = json!({
        "check":Check::Architecture,
        "findings":baseline.len(),
        "clean":baseline.is_empty() && skipped.is_empty(),
        "external_rules_skipped":skipped
    });
    if !baseline.is_empty() {
        check["baseline"] = baseline
            .into_iter()
            .map(|(rule, path, message)| json!({"rule": rule, "path": path, "message": message}))
            .collect();
    }
    check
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
fn reconcile(baseline: &mut [Finding<'_>], reported: &Value) -> Result<()> {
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
    ensure!(*baseline == claimed, mismatch());
    Ok(())
}

/// A literal argument list, validated before opening a scratch checkout.
pub(super) struct Program {
    check: Check,
    key: &'static str,
    binary: String,
    args: VecDeque<String>,
}

impl Program {
    pub(super) fn load(check: Check) -> Result<Self> {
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
        Self::parse(check, key, &configured)
    }

    fn parse(check: Check, key: &'static str, configured: &str) -> Result<Self> {
        let invalid = || Error::invalid_argument(format!("invalid {key} arguments"));
        let mut args: VecDeque<String> = serde_json::from_str(configured).with_context(invalid)?;
        ensure!(!args.iter().any(|arg| arg.contains('\0')), invalid());
        let binary = args
            .pop_front()
            .filter(|s| !s.trim().is_empty())
            .context(Error::invalid_argument("empty verification command"))?;
        Ok(Self { check, key, binary, args })
    }

    pub(super) fn run(self, root: &Path, snapshot: &str) -> Result<Value> {
        let scratch = Repository::open(root)?.scratch(snapshot)?;
        let mut command = scratch.command(&self.binary);
        command.args(self.args).stdout(Stdio::null()).stderr(Stdio::null());
        let result = command.status().with_context(|| {
            Error::failed_precondition(format!("could not run {}", self.key))
                .with_reason(UNAVAILABLE)
        })?;
        ensure!(
            result.success(),
            Error::failed_precondition(format!("{} failed ({result})", self.key))
        );
        Ok(json!({"check":self.check,"program":self.binary,"exit":result.code()}))
    }
}
