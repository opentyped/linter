use super::entry::{Entry, TIMEOUT};
use crate::{ProjectAccess::ReadOnly, database_error, open_existing_project};
use anyhow::{Result, ensure};
use error::Error;
use rusqlite::{Connection, Rows, ToSql, params_from_iter};
use serde::Serialize;
use std::path::Path;
use utoipa::{IntoParams, ToSchema};

/// All supplied criteria must match. Cursors are exclusive database ids.
#[derive(Default, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct Filter {
    /// Exact severity (error, warn, info, debug or trace).
    pub level: Option<String>,
    /// Exact event target.
    pub target: Option<String>,
    /// Assignment id.
    pub assignment: Option<String>,
    /// Run id.
    pub run: Option<String>,
    /// One exact field match in key=value form.
    pub field: Option<String>,
    /// Older entries, newest first.
    #[param(minimum = 1)]
    pub before: Option<i64>,
    /// Poll for newer entries, oldest first. Mutually exclusive with before.
    #[param(minimum = 0)]
    pub after: Option<i64>,
    /// Page size, default 50.
    #[param(minimum = 1, maximum = 200)]
    pub limit: Option<u16>,
}

/// A bounded page in the requested direction.
#[derive(Default, Serialize, ToSchema)]
#[schema(as = LogsListResponse)]
pub struct Page {
    /// Matching entries.
    pub logs: Vec<Entry>,
    /// Continue with this before or after id when more entries are available.
    #[schema(required)]
    pub next_cursor: Option<i64>,
}

/// Newest 50 entries before the optional cursor.
///
/// # Errors
/// The project could not be opened or read.
pub fn list(root: &Path, before: Option<i64>) -> Result<Vec<Entry>> {
    Ok(find_page(root, &Filter { before, ..Filter::default() })?.logs)
}

/// Read without creating project storage or installing tables.
///
/// # Errors
/// A filter is invalid or the project could not be opened or read.
pub fn find_page(root: &Path, filter: &Filter) -> Result<Page> {
    filter.validate()?;
    let Some(db) = open_existing_project(root, ReadOnly, TIMEOUT)? else {
        return Ok(Page::default());
    };
    if !db.table_exists(Some(rusqlite::MAIN_DB), c"log").map_err(database_error)? {
        return Ok(Page::default());
    }
    filter.read(&db).map_err(database_error)
}

impl Filter {
    fn validate(&self) -> Result<()> {
        ensure!(
            matches!((self.before, self.after), (None, None | Some(0..)) | (Some(1..), None)),
            Error::invalid_argument("Use either a positive before id or a nonnegative after id")
        );
        ensure!(
            matches!(self.limit, None | Some(1..=200)),
            Error::invalid_argument("Expected a page size from 1 to 200").at("limit")
        );
        if let Some(level) = &self.level {
            ensure!(
                matches!(
                    level.to_ascii_lowercase().as_str(),
                    "error" | "warn" | "info" | "debug" | "trace"
                ),
                Error::invalid_argument("Expected error, warn, info, debug or trace").at("level")
            );
        }
        if let Some(field) = &self.field {
            ensure!(
                field.split_once('=').is_some_and(|(key, _)| !key.trim().is_empty()),
                Error::invalid_argument("Expected key=value").at("field")
            );
        }
        Ok(())
    }

    fn read(&self, db: &Connection) -> Result<Page> {
        // Keep equality predicates visible to SQLite's target, level and id indexes.
        let mut sql = String::from(
            "SELECT id, at, level, target, message, fields, run_id, assignment_id FROM log WHERE 1",
        );
        let mut args: Vec<&dyn ToSql> = Vec::new();
        let level = self.level.as_ref().map(|s| s.to_ascii_lowercase());
        for (predicate, value) in [
            (" AND level = ?", &level),
            (" AND target = ?", &self.target),
            (" AND run_id = ?", &self.run),
            (" AND assignment_id = ?", &self.assignment),
        ] {
            if let Some(value) = value {
                sql.push_str(predicate);
                args.push(value);
            }
        }
        let pair = self.field.as_ref().and_then(|f| f.split_once('='));
        if let Some((key, value)) = &pair {
            sql.push_str(
                " AND EXISTS (SELECT 1 FROM json_each(log.fields) WHERE key = ? AND value = ?)",
            );
            args.push(key);
            args.push(value);
        }
        if let Some(before) = &self.before {
            sql.push_str(" AND id < ?");
            args.push(before);
        }
        if let Some(after) = &self.after {
            sql.push_str(" AND id > ? ORDER BY id ASC");
            args.push(after);
        } else {
            sql.push_str(" ORDER BY id DESC");
        }
        let limit = self.limit.unwrap_or(50);
        let extra = limit + 1;
        sql.push_str(" LIMIT ?");
        args.push(&extra);
        let mut statement = db.prepare(&sql)?;
        let rows = statement.query(params_from_iter(args))?;
        Page::collect(rows, usize::from(limit))
    }
}

impl Page {
    fn collect(mut rows: Rows<'_>, limit: usize) -> Result<Self> {
        let mut page = Self::default();
        while let Some(row) = rows.next()? {
            if page.logs.len() == limit {
                page.next_cursor = page.logs.last().map(|entry| entry.id);
                break;
            }
            page.logs.push(Entry {
                id: row.get(0)?,
                at: row.get(1)?,
                level: row.get(2)?,
                target: row.get(3)?,
                message: row.get(4)?,
                fields: serde_json::from_str(&row.get::<_, String>(5)?)?,
                run_id: row.get(6)?,
                assignment_id: row.get(7)?,
            });
        }
        Ok(page)
    }
}
