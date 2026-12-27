use std::collections::{BTreeMap, HashSet};

use anyhow::Result;
use graph::DeclarationId;
use rusqlite::Connection;
use sea_query::{Expr, ExprTrait as _, Query};

use super::Digest;
use crate::Document;
use crate::{code::DeclarationColumn, database::run};

/// One digest and its source text per searchable declaration.
pub(crate) struct DigestMap<'a>(BTreeMap<DeclarationId, (Digest, &'a str)>);

impl<'a> DigestMap<'a> {
    /// Skip cached texts before sorting and deduplicating the rest.
    pub(super) fn missing(&self, kept: &HashSet<Digest>) -> BTreeMap<Digest, &'a str> {
        self.0.values().filter(|(digest, _)| !kept.contains(digest)).copied().collect()
    }

    /// Attach digests after the new declarations have been written.
    pub(crate) fn keep(&self, on: &Connection) -> Result<()> {
        for (declaration, (digest, _)) in &self.0 {
            let mut keep = Query::update();
            keep.table(DeclarationColumn::Table)
                .value(DeclarationColumn::Digest, *digest)
                .and_where(Expr::col(DeclarationColumn::Id).eq(u32::from(*declaration)));
            run(on, &keep)?;
        }
        Ok(())
    }
}

impl<'a> TryFrom<&'a [Document]> for DigestMap<'a> {
    type Error = error::Error;

    fn try_from(documents: &'a [Document]) -> Result<Self, Self::Error> {
        let mut entries = BTreeMap::new();
        for doc in documents {
            let text = doc.text.as_str();
            if entries.insert(doc.declaration, (Digest::of(text), text)).is_some() {
                return Err(error::Error::invalid_argument(format!(
                    "multiple search documents for declaration {}",
                    doc.declaration.index()
                )));
            }
        }
        Ok(Self(entries))
    }
}
