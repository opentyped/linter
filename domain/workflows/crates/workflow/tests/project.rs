//! Project knowledge and disposable workflow storage across real checkouts.
use anyhow::Result;
use workflow::{Catalog, Definition, Project, Skill};

#[test]
fn overrides_survive_a_fresh_checkout_and_reset_to_builtins() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let root = Project::init(dir.path())?;
    let project = Project::open(&root)?;
    let builtin = Catalog::builtin()?;
    let loaded = project.library().catalog()?;
    assert_eq!(loaded.tasks.len(), builtin.tasks.len());
    assert!(loaded.tasks.iter().all(|task| !task.outputs.is_empty()));
    assert!(!root.join(".stopslop/skills").exists());
    let id = "process/blind";
    let before = loaded.inspect(Some("skill"), Some(id))?;
    project.library().delete("skill", id).unwrap_err();
    project.library().save(&Definition::Skill(Skill {
        id: id.into(),
        body: "# Read the requirements first\n".into(),
        preload: false,
    }))?;
    let overlay = project.library().compare("skill", id)?;
    assert_eq!(overlay["origin"], "override");
    assert_eq!(overlay["builtin"], before);
    drop(project);
    std::fs::remove_dir_all(root.join(".stopslop/local"))?;
    let clone = Project::open(&root)?;
    assert_eq!(clone.library().compare("skill", id)?, overlay);
    clone.library().delete("skill", id)?;
    assert_eq!(clone.library().catalog()?.inspect(Some("skill"), Some(id))?, before);
    Ok(())
}
