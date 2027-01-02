//! Follow the bundled package workflow from a real checkout to a read-only plan
//! or a reviewed annotation patch. Failed submissions must leave the task retryable.
use anyhow::{Context as _, Result, bail, ensure};
use serde_json::{Value, json};
use std::{collections::BTreeMap, fs, path::Path, process::Command};
use store::annotations;
use workflow::{
    Assignment, Brief, Changes, Claim, Consolidate, Handoff, Project, Run, Start, Submit,
};

const ORDER: &str = "orders/quote.py";
const INVOICE: &str = "invoices/price.py";
const READ: &str = "orders/quote.py:2-2";
const LOAD: &str = "invoices/price.py:2-2";

fn note(root: &Path, path: &str, run: Option<i64>) -> Result<i64> {
    let draft = serde_json::from_value(json!({
        "path":path, "start_line":2, "end_line":2, "group":"std/io", "workflow_id":run,
        "note":"Read bytes from a path. Keep tax rules with the caller."
    }))?;
    Ok(annotations::save(root, &draft)?.content.id)
}

#[test]
fn reconcile_package_decisions_with_source_and_reviewed_notes() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let root = temp.path();
    ensure!(Command::new("git").current_dir(root).args(["init", "-q"]).status()?.success());
    fs::create_dir(root.join("orders"))?;
    fs::create_dir(root.join("invoices"))?;
    fs::write(
        root.join(ORDER),
        "def quote(path):\n    raw = path.read_bytes()\n    return int(raw)\n\ndef tax(n): return n // 10\n",
    )?;
    fs::write(
        root.join(INVOICE),
        "def price(path):\n    raw = path.read_bytes()\n    return int(raw)\n",
    )?;
    let project = Project::open(&Project::init(root)?)?;
    let reused = note(root, ORDER, None)?;
    for mode in ["full", "plan"] {
        let run = Start {
            name: "packages".into(),
            mode: Some(mode.into()),
            request: "Find shared file reads without moving pricing rules.".into(),
            previous_run: None,
        }
        .execute(&project)?;
        let mut review = Review {
            project: &project,
            run: run.header.id,
            files: snapshots::Repository::open(root)?.files(&run.baseline)?,
            reused,
            created: None,
        };
        let finished = review.run_stages(run)?;
        review.check_result(&finished, root)?;
    }

    let mut local = project
        .library()
        .catalog()?
        .tasks
        .into_iter()
        .find(|t| t.id == "design/extraction")
        .context("extraction task")?;
    let output = local.outputs.remove("proposals").context("proposals output")?;
    local.outputs.insert("choices".into(), output);
    let err = project.library().save(&workflow::Definition::Task(local)).unwrap_err();
    assert!(format!("{err:#}").contains("design/extraction.proposals"), "{err:#}");
    Ok(())
}

struct Review<'a> {
    project: &'a Project,
    run: i64,
    files: Vec<String>,
    reused: i64,
    created: Option<i64>,
}

impl Review<'_> {
    fn check_result(&self, finished: &Run, root: &Path) -> Result<()> {
        let diff = Changes {
            run: self.run,
            stage: None,
            assignment: None,
            summary: true,
            offset: None,
            limit: None,
        }
        .execute(self.project)?;
        assert!(finished.stages.iter().any(|s| s.name == "proposal"));
        assert_eq!(finished.stages.last().context("missing report")?.name, "verification");
        if finished.header.mode == "plan" {
            assert_eq!(finished.header.status, "complete");
            assert!(self.created.is_none() && diff.text.is_empty());
        } else {
            assert_eq!(finished.header.status, "review");
            let id = self.created.context("missing new note")?;
            assert_eq!(diff.text.trim(), format!("A\t.stopslop/annotations/{id}.yml"));
            assert!(!root.join(format!(".stopslop/annotations/{id}.yml")).exists());
        }
        Ok(())
    }

    fn run_stages(&mut self, mut run: Run) -> Result<Run> {
        while let Some(stage) = run.stages.iter().find(|s| s.status == "active") {
            if let [group] = stage.assignments.as_slice() {
                let position = stage.position;
                run = self.run_group(group)?;
                assert_eq!(run.stages[position - 1].status, "complete");
                continue;
            }
            let mut reviews = BTreeMap::new();
            for item in stage.assignments.iter().filter(|a| a.role == "group") {
                self.run_group(item)?;
                reviews.insert(
                    item.name.clone(),
                    format!("Reviewed {} for pricing and file access.", item.name),
                );
            }
            assert!(reviews.len() > 1, "unexpected coordinator in {}", stage.name);
            let lead = stage
                .assignments
                .iter()
                .find(|a| a.role == "coordinator")
                .context("coordinator")?;
            let brief = Claim { assignment: lead.id.clone(), agent: "lead".into(), select: None }
                .execute(self.project)?;
            let handoff = Handoff {
                decision: "Keep pricing local.".into(),
                action: format!("Reviewed {}.", stage.name),
                next: "Check shared reads.".into(),
            };
            run = Consolidate { assignment: brief.assignment, reviews, handoff }
                .execute(self.project)?;
        }
        Ok(run)
    }

    fn run_group(&mut self, item: &Assignment) -> Result<Run> {
        Claim { assignment: item.id.clone(), agent: item.name.clone(), select: None }
            .execute(self.project)?;
        let mut result = None;
        for task in &item.tasks {
            let brief = self.project.brief(&item.id)?;
            assert_eq!(brief.current.position, task.position);
            let outputs = match task.task.as_str() {
                "describe/inventory" => self.inventory(&brief)?,
                "evaluate/generality" => self.ledger(&brief)?,
                "change/annotations" => self.annotate(&brief)?,
                "design/extraction" => self.decide(&brief)?,
                id => supporting_output(id)?,
            };
            result = Some(submit(&brief, outputs)?.execute(self.project)?);
        }
        result.context("group has no tasks")
    }

    fn inventory(&self, brief: &Brief) -> Result<Value> {
        let other: BTreeMap<_, _> = self
            .files
            .iter()
            .filter(|p| !matches!(p.as_str(), ORDER | INVOICE))
            .map(|p| (p, "Review metadata"))
            .collect();
        let owner = |path: &str, paths: Value| {
            json!({"domain":"sales","path":path,
            "purpose":"Price a sale","callers":["checkout"],"dependencies":[],"paths":paths})
        };
        let inventory = json!({"owners":[
            owner(".", json!(other.keys().collect::<Vec<_>>())),
            owner("orders", json!([ORDER])), owner("invoices",json!([INVOICE]))],
            "exclusions":[],"gaps":[]});
        let mut omitted = submit(brief, json!({"inventory":inventory}))?;
        omitted.omitted.insert("counts".into(), "No counts.".into());
        assert!(
            omitted
                .execute(self.project)
                .err()
                .context("accepted omitted package counts")?
                .to_string()
                .contains("counts")
        );
        let good = json!({"inventory":inventory,"counts":{"packages":[
            {"package":".","signatures":[],"without_signatures":other},
            {"package":"orders","signatures":[
                {"symbol":"orders.quote","range":"orders/quote.py:1-3"},
                {"symbol":"orders.tax","range":"orders/quote.py:5-5"}]},
            {"package":"invoices","signatures":[
                {"symbol":"invoices.price","range":"invoices/price.py:1-3"}]}
        ]}});
        let mut bad = good.clone();
        bad["counts"]["packages"][2]["signatures"][0]["range"] = json!("invoices/price.py:1-40");
        self.reject(brief, bad, "beyond end")?;
        let mut bad = good.clone();
        bad["counts"]["packages"][0]["without_signatures"] = json!({});
        self.reject(brief, bad, "need files")?;
        let mut bad = good.clone();
        bad["inventory"]["owners"][0]["paths"] = json!([ORDER]);
        self.reject(brief, bad, "repeated")?;
        let mut bad = good.clone();
        bad["inventory"]["owners"][1]["paths"] = json!([]);
        self.reject(brief, bad, "missing from coverage")?;
        Ok(good)
    }

    fn ledger(&self, brief: &Brief) -> Result<Value> {
        let read = |span: &str| {
            json!({"span":span,"contract":"Read bytes","group":"std/io",
            "destination":"packages/io","example":"Load a photo"})
        };
        let row = |symbol: &str, range: &str, operations: Value| {
            json!({"symbol":symbol,"range":range,
            "owner":"sales","layer":"domain","callers":["checkout"],"policy":["tax"],
            "verdict":"Keep pricing local","operations":operations})
        };
        let good = json!({"ledger":{"signatures":[
            row("orders.tax","orders/quote.py:5-5",json!([])),
            row("orders.quote","orders/quote.py:1-3",json!([read(READ)])),
            row("invoices.price","invoices/price.py:1-3",json!([read(LOAD)]))
        ],"gaps":[]}});
        let mut bad = good.clone();
        bad["ledger"]["signatures"] = json!([]);
        self.reject(brief, bad, "missing signature")?;
        let mut bad = good.clone();
        bad["ledger"]["signatures"][2] = good["ledger"]["signatures"][1].clone();
        self.reject(brief, bad, "repeated signature")?;
        let mut bad = good.clone();
        bad["ledger"]["signatures"][1]["operations"][0]["span"] = json!("orders/quote.py:4-5");
        self.reject(brief, bad, "outside")?;
        Ok(good)
    }

    fn annotate(&mut self, brief: &Brief) -> Result<Value> {
        let root = Path::new(brief.workspace.worktree.as_deref().context("missing checkout")?);
        let id = note(root, INVOICE, Some(self.run))?;
        self.created = Some(id);
        let good = json!({"notes":[id,self.reused],"targets":{"links":[
            {"target":READ,"id":self.reused},
            {"target":LOAD,"id":id}
        ],"unresolved":[],"omitted":[]}});
        let mut bad = good.clone();
        bad["targets"]["links"][0]["id"] = json!(id);
        bad["targets"]["links"][1]["id"] = json!(self.reused);
        self.reject(brief, bad, "must cover")?;
        let mut bad = good.clone();
        bad["targets"]["links"] = json!([]);
        self.reject(brief, bad, "missing annotation")?;
        let mut bad = good.clone();
        bad["notes"] = json!([id]);
        self.reject(brief, bad, "unlisted")?;
        Ok(good)
    }

    fn decide(&self, brief: &Brief) -> Result<Value> {
        let (first, second) = if let Some(id) = self.created {
            (self.reused.to_string(), id.to_string())
        } else {
            (READ.to_owned(), LOAD.to_owned())
        };
        let proposal = |evidence: Value| {
            json!({"proposals":{"groups":[{
                "concept":"std/io","evidence":evidence,"consumers":["orders","invoices"],
                "decision":"reuse","destinations":["pathlib"],"examples":["path.read_bytes()"],
                "exclusions":["pricing"],"cost":"No new dependency","next":"Retain both calls"
            }]}})
        };
        self.reject(brief, proposal(json!([first])), "missing extraction")?;
        self.reject(brief, proposal(json!([first, first])), "repeated")?;
        let wrong = if self.created.is_some() { json!([READ, LOAD]) } else { json!(["1", "2"]) };
        self.reject(brief, proposal(wrong), "unknown")?;
        Ok(proposal(json!([first, second])))
    }

    fn reject(&self, brief: &Brief, outputs: Value, reason: &str) -> Result<()> {
        let error = submit(brief, outputs)?
            .execute(self.project)
            .err()
            .with_context(|| format!("accepted invalid submission, expected {reason}"))?;
        assert!(error.to_string().contains(reason), "expected {reason}, got {error:#}");
        assert_eq!(self.project.brief(&brief.assignment)?.current.position, brief.current.position);
        Ok(())
    }
}

fn submit(brief: &Brief, outputs: Value) -> Result<Submit> {
    Ok(Submit {
        assignment: brief.assignment.clone(),
        position: brief.current.position,
        outputs: serde_json::from_value(outputs)?,
        omitted: BTreeMap::new(),
        blocked: None,
    })
}

fn supporting_output(id: &str) -> Result<Value> {
    Ok(match id {
        "describe/requirements" => {
            json!({"brief":"A buyer paying 10 owes 1 in tax.","evidence":"Buyer example in the order terms."})
        }
        "design/independent" => json!({"proposal":"Amount owns tax. For a price of 10, charge 1."}),
        "design/domains" => json!({"ownership":"Sales owns tax. File reads belong outside Sales."}),
        "design/concepts" => json!({"model":"Price represents the amount before tax."}),
        "design/responsibilities" => json!({"guarantees":"Price.tax(10) returns 1."}),
        "design/architecture" => json!({"candidate":"Sales imports the shared file reader."}),
        "evaluate/alternatives" => {
            json!({"comparison":"Both models can add a discount without changing file reads."})
        }
        "design/solution" => json!({"structure":"Keep sales local. Share the file reader."}),
        "design/interfaces" => json!({"contracts":"tax(amount) returns the tax owed."}),
        "evaluate/outline" => json!({"verdicts":"A buyer can predict that tax(10) returns 1."}),
        "evaluate/architecture" => json!({"ownership":"Sales owns pricing, not file reads."}),
        "evaluate/concepts" => {
            json!({"concepts":"Price owns the amount. It needs no file handle."})
        }
        "evaluate/report" => {
            json!({"report":"Both reads use the same library. Keep pricing local."})
        }
        _ => bail!("unexpected package task {id}"),
    })
}
