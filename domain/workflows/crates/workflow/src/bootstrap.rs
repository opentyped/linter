//! Read bundled YAML on explicit seed requests.
use crate::{
    Catalog, Skill, Step, Task, Workflow,
    definition::COMPLIANCE,
    design::{BEHAVIOR, CONCEPTS},
    setup::{EXISTING, INDEPENDENT, NEW, REPORT},
};
use ::error::Error;
use anyhow::{Context as _, Result, ensure};
use include_dir::{Dir, File, include_dir};
use serde::Deserialize;
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;

static SOURCE: Dir = include_dir!("$CARGO_MANIFEST_DIR/../../workflow");

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Lesson {
    body: String,
}

#[derive(Deserialize)]
struct Layout {
    description: String,
    steps: Vec<BTreeMap<String, Assignments>>,
}

#[derive(Deserialize)]
#[serde(untagged, deny_unknown_fields)]
enum Assignments {
    Ordered(Vec<String>),
    Independent { parallel: Vec<String> },
}

/// One bundled definition, identified by its path within its catalog.
pub(crate) struct Bootstrap {
    id: String,
    text: &'static str,
}

impl Bootstrap {
    // SHA-256 of each 0.3.1 bundled Workflow serialized in declaration order.
    // These releases predate seed provenance. Preserve even a one-field project edit.
    pub(super) fn previous_default(flow: &Workflow) -> Result<bool> {
        let expected = match flow.id.as_str() {
            "design" => "2e0f0569b99a594f269fdbac81c0ed3d7526b13ef8871356f44f97ccdd5170dc",
            "packages" => "1a3388fb1763fdc00b19f36b1103bf11021523952dc1f0a0d0db1547f8cebfb6",
            "refactor" => "573b6f63ab6e2147442adc6d024d34daec58d542c9695f18e6f6f52c3e2e94ab",
            EXISTING => "2b337e64fa4ada7def26b253a70f05bf60d1198e4fcf26f2eb9cffd99d68566d",
            NEW => "1f9b5947cdcd0d4eb2325e1aaea9096de6ff375073733df56a916f15259d8e06",
            _ => return Ok(false),
        };
        Ok(hash::Sha256::of(&serde_json::to_vec(flow)?).to_string() == expected)
    }

    pub(crate) fn seed() -> Result<Catalog> {
        Self::load().context(Error::internal("could not load bundled workflow catalog"))
    }

    fn load() -> Result<Catalog> {
        let skills = Self::grouped("skills")?
            .map(|entry| entry.and_then(Self::skill))
            .collect::<Result<_>>()?;
        let tasks = Self::grouped("tasks")?
            .map(|entry| entry.and_then(Self::task))
            .collect::<Result<_>>()?;
        let workflows = SOURCE
            .files()
            .filter(|file| file.path().extension().is_some_and(|ext| ext == "yml"))
            .map(|file| Self::read("", file)?.workflow())
            .collect::<Result<_>>()?;
        let catalog = Catalog { skills, tasks, workflows };
        catalog.validate()?;
        for flow in &catalog.workflows {
            flow.validate_design()?;
        }
        Ok(catalog)
    }

    fn grouped(kind: &'static str) -> Result<impl Iterator<Item = Result<Self>>> {
        let folder = SOURCE.get_dir(kind).context("missing catalog folder")?;
        Ok(folder.dirs().flat_map(Dir::files).map(move |file| Self::read(kind, file)))
    }

    fn read(kind: &str, file: &'static File<'static>) -> Result<Self> {
        ensure!(
            file.path().extension().is_some_and(|ext| ext == "yml"),
            "expected YAML at {}",
            file.path().display()
        );
        let path = file.path().strip_prefix(kind)?.with_extension("");
        let id = path.to_string_lossy().replace('\\', "/");
        let text = file.contents_utf8().context("invalid UTF-8 in catalog")?;
        Ok(Self { id, text })
    }

    fn skill(self) -> Result<Skill> {
        let lesson: Lesson = serde_saphyr::from_str(self.text).with_context(|| self.id.clone())?;
        Ok(Skill { id: self.id, body: lesson.body })
    }

    fn delegate(&self) -> bool {
        match self.id.as_str() {
            INDEPENDENT | CONCEPTS => true,
            REPORT | COMPLIANCE | BEHAVIOR | crate::design::CONSOLIDATE => false,
            id => id.starts_with("evaluate/"),
        }
    }

    fn task(self) -> Result<Task> {
        let mut item: Map<String, Value> =
            serde_saphyr::from_str(self.text).with_context(|| self.id.clone())?;
        item.insert("delegate".into(), json!(self.delegate()));
        item.insert("id".into(), json!(self.id));
        let task: Task = serde_json::from_value(Value::Object(item))?;
        task.require_evidence()?;
        Ok(task)
    }

    fn workflow(self) -> Result<Workflow> {
        let layout: Layout = serde_saphyr::from_str(self.text).with_context(|| self.id.clone())?;
        let mut steps = Vec::new();
        for mut stage in layout.steps {
            ensure!(stage.len() == 1, "expected one stage name in {}", self.id);
            let (name, tasks) = stage.pop_first().context("missing stage")?;
            let (tasks, parallel) = match tasks {
                Assignments::Ordered(ids) => (ids, false),
                Assignments::Independent { parallel } => (parallel, true),
            };
            steps.push(Step { name, tasks, parallel });
        }
        Ok(Workflow { id: self.id, description: layout.description, steps })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_bundled_task_works_through_a_distinct_case() -> Result<()> {
        let mut cases = std::collections::BTreeSet::new();
        let catalog = Bootstrap::seed()?;
        assert!(!catalog.tasks.is_empty());
        for task in &catalog.tasks {
            let mut lines = task.example.lines();
            for label in ["Input", "Action", "Result"] {
                let prefix = format!("- **{label}** ");
                let text = lines.next().and_then(|line| line.strip_prefix(&prefix));
                assert!(text.is_some_and(|s| !s.trim().is_empty()), "{} needs {label}", task.id);
            }
            assert!(cases.insert(&task.example), "{} repeats another example", task.id);
        }
        Ok(())
    }

    #[test]
    fn skill_preserves_the_path_id_and_literal_body() -> Result<()> {
        let entry = Bootstrap {
            id: "process/example".into(),
            text: "body: |\n  # Example\n\n  - Keep: this\n    indentation.\n",
        };
        let skill = entry.skill()?;
        assert_eq!(skill.id, "process/example");
        assert_eq!(skill.body, "# Example\n\n- Keep: this\n  indentation.\n");
        Ok(())
    }

    #[test]
    fn skill_requires_a_body_and_rejects_embedded_ids() -> Result<()> {
        for text in ["# Bare Markdown", "{}", "id: other/name\nbody: example"] {
            let entry = Bootstrap { id: "process/example".into(), text };
            let error = entry.skill().err().context("accepted invalid skill")?;
            assert_eq!(error.to_string(), "process/example");
        }
        Ok(())
    }

    #[test]
    fn non_mapping_task_preserves_the_source_id_internally() -> Result<()> {
        let entry = Bootstrap { id: "evaluate/example".into(), text: "- unexpected sequence" };
        let error = entry.task().err().context("accepted a sequence as a task")?;
        assert_eq!(error.to_string(), "evaluate/example");
        assert_ne!(error.root_cause().to_string(), "evaluate/example");
        Ok(())
    }
}
