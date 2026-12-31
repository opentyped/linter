//! A fixed project is known at initialization. In anywhere mode it is known on the first call.
use std::{
    path::{Path, PathBuf},
    sync::{Mutex, PoisonError},
};
use workflow::Library;

const ABOUT: &str = include_str!("guide.txt");

#[derive(Default)]
pub(super) struct Preload {
    project: Mutex<Option<PathBuf>>,
}

impl Preload {
    pub(super) fn instructions(directory: Option<&Path>, assignment: Option<&str>) -> String {
        if let Some(id) = assignment {
            return format!(
                "Work only on assignment {id}. Call workflow_brief first. Follow its skills. Read only its inputs with workflow_output. Submit at the current position. Project tools use the assigned checkout automatically. Ask the harness to resume blocked work."
            );
        }
        let root = directory.and_then(|path| workflow::root(path).ok());
        format!("{ABOUT}\n{}", lessons(root.as_deref()))
    }

    pub(super) fn select(&self, directory: &Path) -> Option<String> {
        let root = workflow::root(directory).ok()?;
        let mut current = self.project.lock().unwrap_or_else(PoisonError::into_inner);
        if current.as_ref() == Some(&root) {
            return None;
        }
        let skills = lessons(Some(&root));
        *current = Some(root);
        drop(current);
        Some(format!(
            "Use this project's preloaded skills in place of previous defaults.\n{skills}"
        ))
    }
}

fn lessons(directory: Option<&Path>) -> String {
    match Library::startup(directory) {
        Ok(skills) if skills.is_empty() => "No skills selected for preload.".into(),
        Ok(skills) => skills
            .into_iter()
            .map(|s| format!("{}\n{}", s.id, s.body.trim()))
            .collect::<Vec<_>>()
            .join("\n\n"),
        Err(problem) => format!("Could not load project skills. Review the catalog. {problem}"),
    }
}
