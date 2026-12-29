//! The root SQL file is valid as a whole. Each owner installs only its own section.
use anyhow::{Context as _, Result};

/// Independently installed parts of the project database.
#[derive(Clone, Copy)]
pub enum Schema {
    /// Architecture lock and project state.
    Architecture,
    /// Markdown outlines installed during seed.
    Templates,
    /// Reviewed Markdown and its source evidence.
    Documents,
    /// Workflow snapshots, also referenced by annotations.
    Runs,
    /// Editable catalog and derived progress.
    Workflows,
    /// Grouped notes on lines, files or directories.
    Annotations,
    /// Completed operations from all local clients.
    Logs,
    /// Rebuildable code index and preserved search data.
    Index,
}

impl Schema {
    /// SQL statements for one section, including complete trigger bodies.
    ///
    /// # Errors
    /// The compiled schema is missing the named section.
    pub fn sql(self) -> Result<&'static str> {
        let header = match self {
            Self::Architecture => "architecture",
            Self::Templates => "templates",
            Self::Documents => "documents",
            Self::Runs => "runs",
            Self::Workflows => "workflows",
            Self::Annotations => "annotations",
            Self::Logs => "logs",
            Self::Index => "index",
        };
        include_str!("../../../../../schema.sql")
            .split("\n-- [")
            .filter_map(|part| part.split_once(']'))
            .find_map(|(name, sql)| (name == header).then_some(sql))
            .with_context(|| format!("missing [{header}] in schema.sql"))
    }
}
