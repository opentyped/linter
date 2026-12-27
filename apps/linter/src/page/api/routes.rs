mod architecture;
mod catalog;
mod docs;
mod map;
mod openapi;
mod problems;
mod run;
mod selections;
mod templates;
mod tools;

use super::{error::Error, extract::Payload, state::Resources};
use axum::{http::Uri, response::Response};

pub(super) fn all() -> Resources {
    Resources::new()
        .merge(architecture::routes())
        .merge(catalog::routes())
        .merge(docs::routes())
        .merge(templates::routes())
        .merge(run::routes())
        .merge(selections::routes())
        .merge(tools::routes())
        .merge(map::routes())
        .merge(problems::routes())
        .merge(openapi::routes())
}

pub(super) async fn missing(uri: Uri, _: Payload) -> Result<Response, Error> {
    if uri.path().starts_with("/api/") {
        Err(Error::unknown())
    } else {
        Ok(super::super::assets::page(uri.path()))
    }
}
