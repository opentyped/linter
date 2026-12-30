//! The root SQL file is valid as a whole. Each owner installs only its own section.
use anyhow::{Context as _, Result};

/// Independently installed parts of the project database.
#[derive(Clone, Copy)]
pub enum Schema {
    /// Workflow runs and their submissions.
    Workflows,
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
            Self::Workflows => "workflows",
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
