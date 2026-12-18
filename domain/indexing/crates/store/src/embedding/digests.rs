use std::collections::BTreeMap;

use anyhow::Result;
use graph::DeclarationId;
use rusqlite::Connection;
use sea_query::{Expr, ExprTrait as _, Query};

use super::Digest;
use crate::search::Document;
use crate::{code::DeclarationColumn, database::run};

/// What the text of each declaration that has one is known by, by the declaration.
pub(crate) struct DigestMap(BTreeMap<DeclarationId, Digest>);

impl DigestMap {
    /// Has each declaration kept with what its text is known by, where it has one.
    pub(crate) fn keep(&self, on: &Connection) -> Result<()> {
        for (declaration, digest) in &self.0 {
            let mut keep = Query::update();
            keep.table(DeclarationColumn::Table)
                .value(DeclarationColumn::Digest, *digest)
                .and_where(Expr::col(DeclarationColumn::Id).eq(u32::from(*declaration)));
            run(on, &keep)?;
        }
        Ok(())
    }
}

impl From<&[Document]> for DigestMap {
    fn from(documents: &[Document]) -> Self {
        Self(documents.iter().map(|it| (it.declaration, Digest::of(&it.text))).collect())
    }
}
