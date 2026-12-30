//! Read project events without logging the poll itself.
use super::run::ASSIGNMENT;
use crate::api::{
    error::Error,
    reply::{Reply, json},
    state::{AppState, Resources, Work},
};
use axum::{extract::State, http::Uri};
use serde::Serialize;
use std::sync::Arc;
use store::logs::{self, Filter, Page};
use utoipa::ToSchema;
use utoipa_axum::routes;

pub(super) fn routes() -> Resources {
    Resources::new().routes(routes!(list))
}

#[derive(Serialize, ToSchema)]
#[schema(as = LogsListResponse)]
struct ListResponse(#[schema(inline)] Page);

/// Newest matching events first. Poll with after for subsequent events in insertion order.
#[utoipa::path(
    get, path = "/api/logs", operation_id = "listLogs",
    params(Filter),
    responses((status = 200, body = ListResponse), Error)
)]
async fn list(State(state): State<Arc<AppState>>, uri: Uri) -> Reply<ListResponse> {
    let Some(filter) = filters(uri.query().unwrap_or_default()) else {
        return Err(Error(::error::Error::invalid_argument("Invalid log filters or cursor")));
    };
    json(state, Work::Read, move |state| {
        logs::find_page(&workflow::root(&state.directory)?, &filter).map(ListResponse)
    })
    .await
}

// The server builds Axum without the query extractor. Split before decoding so
// field values can contain escaped separators, spaces and literal plus signs.
fn filters(query: &str) -> Option<Filter> {
    let mut filter = Filter::default();
    for pair in query.split('&').filter(|pair| !pair.is_empty()) {
        let (key, value) = pair.split_once('=')?;
        let value = decode(value)?;
        match decode(key)?.as_str() {
            "level" if filter.level.is_none() => filter.level = Some(value),
            "target" if filter.target.is_none() => filter.target = Some(value),
            ASSIGNMENT if filter.assignment.is_none() => filter.assignment = Some(value),
            "run" if filter.run.is_none() => filter.run = Some(value),
            "field" if filter.field.is_none() => filter.field = Some(value),
            "before" if filter.before.is_none() => filter.before = Some(value.parse().ok()?),
            "after" if filter.after.is_none() => filter.after = Some(value.parse().ok()?),
            "limit" if filter.limit.is_none() => filter.limit = Some(value.parse().ok()?),
            _ => return None,
        }
    }
    Some(filter)
}

fn decode(value: &str) -> Option<String> {
    let mut bytes = value.bytes();
    let mut decoded = Vec::with_capacity(value.len());
    while let Some(byte) = bytes.next() {
        decoded.push(match byte {
            b'+' => b' ',
            b'%' => {
                let high = char::from(bytes.next()?).to_digit(16)?;
                let low = char::from(bytes.next()?).to_digit(16)?;
                u8::try_from(high * 16 + low).ok()?
            }
            _ => byte,
        });
    }
    String::from_utf8(decoded).ok()
}
