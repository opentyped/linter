use super::*;
use crate::setup::INDEPENDENT;
use ::error::Kind;
use anyhow::bail;

#[test]
fn fresh_readers_get_task_specific_inputs_before_comparison() -> Result<()> {
    let catalog = crate::bootstrap::Bootstrap::seed()?;
    for (id, inputs, result) in [
        (INDEPENDENT, "only the sanitized requirements brief", "independent design before"),
        ("design/concepts", "two fresh readers only the candidate names", "confidence before"),
        ("evaluate/naming", "only qualified identifiers", "predicted meanings before"),
        (
            "evaluate/glance",
            "only the path inventory and the name reader only qualified names",
            "independent predictions before",
        ),
        ("evaluate/paths", "only the path inventory", "before opening files"),
    ] {
        let mut run = Run::start(&catalog, "refactor", "review".into(), "full".into())?;
        run.items.retain(|item| item.task.id == id);
        let brief = run.brief();
        let action = brief["action"].as_str().context("missing action")?;
        assert!(action.contains(inputs) && action.contains(result), "{id}: {action}");
        assert!(!action.contains("relevant evidence"), "{id}: {action}");
    }
    Ok(())
}

#[test]
fn interface_review_keeps_reader_inputs_separate_from_review_evidence() -> Result<()> {
    let catalog = crate::bootstrap::Bootstrap::seed()?;
    let mut run = Run::start(&catalog, "refactor", "interfaces".into(), "review".into())?;
    run.items.retain(|item| item.task.id == "evaluate/interfaces");
    let brief = run.brief();
    let action = brief["action"].as_str().context("missing action")?;
    assert!(action.contains("separate fresh reader without tools or prior context"));
    assert!(action.contains(
        "For a part, show only signatures. Record unaided predictions before sharing \
         descriptions, an example and the request."
    ));
    assert!(action.contains("only its code and public contracts"));
    assert!(action.contains("Record predictions before the reviewer compares"));
    assert!(!action.contains("relevant evidence"));
    Ok(())
}

#[test]
fn rejected_updates_leave_the_assignment_untouched() -> Result<()> {
    let catalog = crate::bootstrap::Bootstrap::seed()?;
    let mut run = Run::start(&catalog, "start_new", "setup".into(), "full".into())?;
    let before = json!(&run);
    for (position, status, note, kind) in [
        (2, "done", "stale", Kind::Aborted),
        (1, "done", " ", Kind::InvalidArgument),
        (1, "skipped", "skip", Kind::FailedPrecondition),
        (1, "unknown", "", Kind::InvalidArgument),
    ] {
        let error = run
            .mark(position, Update::Mark(status), note.into(), |_, _| {
                bail!("unexpected setup verification")
            })
            .unwrap_err();
        let error = Error::from(error);
        assert_eq!(error.kind, kind);
        if position == 2 {
            assert_eq!(error.reason.as_deref(), Some("stale_position"));
            assert_eq!(error.details.metadata.get("expected").map(String::as_str), Some("1"));
        }
        if kind == Kind::InvalidArgument {
            let field = error.details.fields.first().context("missing invalid field")?;
            assert_eq!(field.field, if status == "done" { "note" } else { "status" });
        }
        assert_eq!(json!(&run), before);
    }
    Ok(())
}

#[test]
fn approval_requires_a_person() -> Result<()> {
    let catalog = crate::bootstrap::Bootstrap::seed()?;
    let mut run = Run::start(&catalog, "start_new", "setup".into(), "full".into())?;
    for item in &mut run.items {
        if item.task.id == APPROVAL {
            break;
        }
        item.status = "done".into();
    }
    let position = run.current().context("expected approval")?.position;
    let error = run.mark(position, Update::Mark("done"), "yes".into(), |_, _| Ok(())).unwrap_err();
    let error = Error::from(error);
    assert_eq!(error.kind, Kind::PermissionDenied);
    assert!(matches!(error.find::<Refusal>(), Some(Refusal::Approval { .. })));
    assert!(run.awaiting_approval());
    Ok(())
}
