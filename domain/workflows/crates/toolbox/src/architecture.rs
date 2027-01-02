//! Read-only architecture operations offered to agents.
use anyhow::Result;
use command::Command;
use download::Cache;
use schemars::JsonSchema;
use serde::Deserialize;
use std::path::Path;

#[derive(Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum Inquiry {
    /// Show layers and coverage gaps. With a path, explain the layers and rules for that existing or proposed file.
    #[serde(rename = "arch_overview")]
    Overview { path: Option<String> },
    /// Show dependency rows from callers to packages, resolved edges, permissions and violations. Pass a file or directory to inspect incoming and outgoing references.
    #[serde(rename = "arch_dependencies")]
    Dependencies { path: Option<String> },
    /// List rules and languages or describe selected names. Use `["stopslop.spec"]` for spec syntax and `["allow"]` for source comments.
    #[serde(rename = "arch_rules")]
    Rules { names: Option<Vec<String>> },
    /// Check paths or the whole repository. Skips rules that run programs. A firm finding must be fixed and cannot be suppressed.
    #[serde(rename = "arch_check")]
    Check {
        paths: Option<Vec<String>>,
        /// List allowed findings separately, including their locations and rules.
        #[serde(default)]
        exceptions: bool,
    },
}

impl Inquiry {
    pub(super) fn answer(self, root: &Path, cache: &Cache) -> Result<String> {
        let exceptions = matches!(&self, Self::Check { exceptions: true, .. });
        let run = |command: Command| {
            command
                .run(root, cache)
                .map(|s| if exceptions { format!("{s:#}") } else { s.to_string() })
                .map_err(|error| workflow::guide_setup(root, error))
        };
        match self {
            Self::Dependencies { path } => run(Command::Dependencies { path }),
            Self::Overview { path: Some(path) } => run(Command::Place { path }),
            Self::Overview { path: None } => {
                let overview = run(Command::Overview {})?;
                let gaps = run(Command::Gaps { max: 25 })?;
                Ok(format!("{overview}\n{gaps}"))
            }
            Self::Rules { names: Some(names) } if !names.is_empty() => {
                run(Command::Describe { names })
            }
            Self::Rules { .. } => run(Command::Catalog {}),
            Self::Check { paths, .. } => {
                run(Command::Check { paths: paths.unwrap_or_default(), no_run: true })
            }
        }
    }
}
