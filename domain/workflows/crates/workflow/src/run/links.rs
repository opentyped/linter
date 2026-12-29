use crate::Update;
use anyhow::{Result, bail, ensure};
use error::Error;
use serde::{Deserialize, Serialize};

/// Related runs and evidence. Older snapshots have no links.
#[derive(Default, Serialize, Deserialize, utoipa::ToSchema)]
pub struct RunLinks {
    /// A prior requirements revision. Its design and approval stay in that run.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub previous_run: Option<i64>,
    /// A fresh run replaced this blocked checklist. The evidence remains readable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub superseded_by: Option<i64>,
    /// Managed Markdown document for this run. Older runs have only a checklist.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub document_id: Option<String>,
}

impl RunLinks {
    pub(super) fn check(&self, update: Update<'_>) -> Result<()> {
        if let Some(next) = self.superseded_by {
            bail!(Error::failed_precondition(format!("this run was replaced by run #{next}")));
        }
        ensure!(
            !matches!(update, Update::Submit) || self.document_id.is_some(),
            Error::failed_precondition(
                "this older run has no document, record evidence on its checklist"
            )
        );
        Ok(())
    }
}
