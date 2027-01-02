//! Project knowledge and disposable workflow storage across real checkouts.
use anyhow::{Context as _, Result};
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};
use utoipa::PartialSchema as _;
use workflow::{Catalog, Definition, Project, Skill, StagePreview};

#[test]
fn previews_add_a_coordinator_only_for_parallel_groups() -> Result<()> {
    let catalog = Catalog::builtin()?;
    let flow = catalog.workflows.iter().find(|f| f.id == "packages").context("missing packages")?;
    let sequential = StagePreview::preview(catalog, flow, "contracts", "full")?;
    let tasks: Vec<_> = sequential
        .assignments
        .iter()
        .map(|step| (step.group.as_str(), step.position, step.task.id.as_str()))
        .collect();
    assert_eq!(tasks, [("outline", 1, "design/interfaces"), ("outline", 2, "evaluate/outline")]);

    let parallel = StagePreview::preview(catalog, flow, "blind", "full")?;
    let (lead, groups) = parallel.assignments.split_last().context("missing blind assignments")?;
    assert_eq!(lead.group, "coordinator");
    assert_eq!(lead.task.id, workflow::CatalogBindings::load()?.lead_review);
    assert!(groups.iter().all(|step| step.group != "coordinator"));
    Ok(())
}

#[test]
fn the_written_stages_are_the_schedule_even_for_a_single_edit() -> Result<()> {
    let catalog = Catalog::builtin()?;
    let workflow: workflow::Workflow = serde_json::from_value(json!({
        "id":"refactor", "description":"Make one approved change.",
        "stages":[{"name":"fix","groups":[{"name":"one","objective":"Update the caller.",
        "tasks":["change/integration"]}]}]
    }))?;
    let preview = StagePreview::preview(catalog, &workflow, "fix", "full")?;
    let [assignment] = preview.assignments.as_slice() else {
        anyhow::bail!("unexpected assignments")
    };
    assert_eq!(assignment.task.id, "change/integration");
    assert_eq!(assignment.position, 1);
    StagePreview::preview(catalog, &workflow, "fix", "plan").unwrap_err();
    Ok(())
}

#[test]
fn package_evidence_cannot_skip_approval_or_edits_in_a_plan() -> Result<()> {
    let catalog = Catalog::builtin()?;
    let workflow: workflow::Workflow = serde_json::from_value(json!({
        "id":"programs", "description":"Inspect reusable programs before editing.",
        "stages":[
            {"name":"review","groups":[{"name":"one","objective":"Inspect.",
              "tasks":["describe/inventory","evaluate/generality","design/extraction"]}]},
            {"name":"approve","groups":[{"name":"owner","objective":"Decide.",
              "tasks":["design/approval"],"context":"report"}]},
            {"name":"edit","groups":[{"name":"one","objective":"Edit.",
              "tasks":["change/integration"]}]},
            {"name":"check","groups":[{"name":"one","objective":"Verify the change.",
              "tasks":["evaluate/report"]}]}
        ]
    }))?;
    let preview = |mode| StagePreview::preview(catalog, &workflow, "check", mode);
    assert!(preview("plan")?.assignments.is_empty());
    assert_eq!(preview("full")?.assignments.len(), 1);
    Ok(())
}

#[test]
fn narrative_answers_are_text_even_when_the_runner_verifies_the_result() -> Result<()> {
    let catalog = Catalog::builtin()?;
    for (id, name) in [("design/navigation", "navigation"), ("evaluate/compliance", "enforcement")]
    {
        let task = catalog.tasks.iter().find(|t| t.id == id).context("missing task")?;
        let output = &task.outputs[name];
        assert_eq!(output.kind, workflow::Kind::Text);
        assert!(output.schema.is_none());
        assert_eq!(output.verify.contains(&workflow::Check::Architecture), name == "enforcement");
    }
    Ok(())
}

#[test]
fn copied_tasks_cannot_introduce_runner_permissions() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let root = Project::init(dir.path())?;
    let project = Project::open(&root)?;
    let catalog = project.library().catalog()?;
    let bindings = workflow::CatalogBindings::load()?;
    let tasks = root.join(".stopslop/tasks/custom");
    std::fs::create_dir_all(&tasks)?;
    let item = catalog.inspect(Some("task"), Some(&bindings.independent))?;
    let mut fields = item.as_object().context("missing task")?.clone();
    assert!(fields.remove("execution").is_none());
    fields.remove("id");
    let file = tasks.join("proposal.yml");
    std::fs::write(&file, serde_saphyr::to_string(&fields)?)?;
    assert_eq!(
        project.library().catalog()?.source("task", "custom/proposal")?.0,
        workflow::Origin::Project
    );

    fields.insert("execution".into(), json!(["consent"]));
    std::fs::write(file, serde_saphyr::to_string(&fields)?)?;
    let rejected = project.library().catalog().err().context("project claimed a trusted role")?;
    assert!(format!("{rejected:#}").contains("execution"));
    Ok(())
}

#[test]
fn copied_tasks_resolve_merged_lessons_without_rewriting_local_definitions() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let root = Project::init(dir.path())?;
    let project = Project::open(&root)?;
    let library = project.library();
    let tasks = root.join(".stopslop/tasks/custom");
    std::fs::create_dir_all(&tasks)?;
    let mut copied = Catalog::builtin()?.inspect(Some("task"), Some("change/tests"))?;
    let Some(fields) = copied.as_object_mut() else { anyhow::bail!("missing task") };
    fields.remove("id");
    copied["skills"] = json!([
        "process/refactoring",
        "purpose/business",
        "process/testing",
        "structure/extension",
        "behavior/errors",
        "structure/removal"
    ]);
    let file = tasks.join("checks.yml");
    let text = serde_saphyr::to_string(&copied)?;
    std::fs::write(&file, &text)?;
    let read = || library.catalog()?.inspect(Some("task"), Some("custom/checks"));
    let resolved = read()?;
    assert_eq!(
        resolved["skills"],
        json!(["process/testing", "purpose/goal", "structure/extension", "behavior/errors"])
    );
    assert_eq!(std::fs::read_to_string(&file)?, text);

    // Saving a fresh task with a missing ID must still fail.
    copied["id"] = json!("custom/new");
    assert!(library.save(&serde_json::from_value(copied)?).is_err());
    let old = "process/refactoring";
    library.save(&Definition::Skill(serde_json::from_value(json!({
        "id": old, "body": "Compare the customer's records."
    }))?))?;
    assert_eq!(read()?["skills"][0], old);
    assert!(library.delete("skill", old).is_err());
    library.save(&serde_json::from_value(resolved.clone())?)?;
    library.delete("skill", old)?;
    assert_eq!(read()?, resolved);
    Ok(())
}

#[test]
fn legacy_catalog_skills_keep_tags_optional() -> Result<()> {
    // Frozen runs store the catalog as JSON, including skills saved before tags existed.
    let legacy = json!({
        "skills":[{"id":"ledger/fees","body":"# Fees\n\nCheck receipts."}],
        "tasks":[], "workflows":[], "origins":{}
    });
    let catalog: Catalog = serde_json::from_value(legacy.clone())?;
    assert!(catalog.skills[0].tags.is_empty());
    assert_eq!(serde_json::to_value(&catalog)?, legacy);
    assert!(catalog.inspect(Some("skill"), None)?[0].get("tags").is_none());
    assert!(catalog.records()[0].metadata.get("tags").is_none());
    assert_eq!(catalog.search_tag(None, "database", None)?["matches"], json!([]));
    let schema = serde_json::to_value(Skill::schema())?;
    let tags = &schema["properties"]["tags"];
    assert_eq!(tags["items"]["enum"], json!(Skill::TAGS));
    assert_eq!(tags["uniqueItems"], true);
    assert_eq!(schema["required"], json!(["id", "body"]));
    Ok(())
}

#[test]
fn bundled_tags_group_related_skills() -> Result<()> {
    let mut domains = BTreeMap::<&str, BTreeSet<&str>>::new();
    for skill in &Catalog::builtin()?.skills {
        assert!(!skill.tags.is_empty(), "missing domain on {}", skill.id);
        for tag in &skill.tags {
            domains.entry(tag).or_default().insert(&skill.id);
        }
    }
    assert_eq!(domains.keys().copied().collect::<Vec<_>>(), Skill::TAGS);
    for (tag, skills) in domains {
        assert!(skills.len() >= 2, "{tag} only covers {skills:?}");
    }
    Ok(())
}

#[test]
fn overrides_cannot_create_a_new_domain_or_leave_a_single_skill() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let root = Project::init(dir.path())?;
    let project = Project::open(&root)?;
    let library = project.library();
    let workers = || library.catalog()?.search_tag(None, "workers", None);
    let mut members = workers()?["matches"].as_array().cloned().unwrap_or_default();
    while members.len() > 2 {
        let Some(member) = members.pop() else { break };
        library.save(&serde_json::from_value(json!({
            "id": member["id"], "body": "Describe delivery.", "tags": ["transport"]
        }))?)?;
    }
    let before = workers()?;
    assert_eq!(before["matches"].as_array().map(Vec::len), Some(2));
    let item = json!({"id":members[0]["id"], "body":"Check delivery.", "tags":["general"]});
    let error = library.save(&serde_json::from_value(item)?).unwrap_err();
    assert!(error.to_string().contains("workers"), "{error}");
    assert_eq!(workers()?, before);

    let file = root.join(".stopslop/skills/local/example.yml");
    std::fs::create_dir_all(root.join(".stopslop/skills/local"))?;
    std::fs::write(&file, "body: Check delivery.\ntags: [new-domain]\n")?;
    let error = library.catalog().unwrap_err();
    assert!(error.to_string().contains("local/example"), "{error}");
    Ok(())
}

#[test]
fn overrides_survive_a_fresh_checkout_and_reset_to_builtins() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let root = Project::init(dir.path())?;
    let project = Project::open(&root)?;
    let builtin = Catalog::builtin()?;
    let loaded = project.library().catalog()?;
    assert_eq!(loaded.tasks.len(), builtin.tasks.len());
    for skill in &builtin.skills {
        assert!(skill.title.is_some() && skill.description.is_some(), "{}", skill.id);
    }
    assert!(loaded.tasks.iter().all(|task| !task.outputs.is_empty()));
    assert!(!root.join(".stopslop/skills").exists());
    let id = "process/blind";
    let before = loaded.inspect(Some("skill"), Some(id))?;
    project.library().delete("skill", id).unwrap_err();
    project.library().save(&Definition::Skill(Skill {
        id: id.into(),
        title: None,
        description: None,
        tags: Vec::new(),
        body: "# Read the requirements first\n".into(),
        preload: false,
    }))?;
    let overlay = project.library().compare("skill", id)?;
    assert_eq!(overlay["origin"], "override");
    assert_eq!(overlay["builtin"], before);
    assert!(overlay["current"].get("tags").is_none());
    drop(project);
    std::fs::remove_dir_all(root.join(".stopslop/local"))?;
    let clone = Project::open(&root)?;
    assert_eq!(clone.library().compare("skill", id)?, overlay);
    clone.library().delete("skill", id)?;
    assert_eq!(clone.library().catalog()?.inspect(Some("skill"), Some(id))?, before);
    Ok(())
}
