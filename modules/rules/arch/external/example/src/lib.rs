use diesel::prelude::*;
use serde::Serialize;
use std::fmt;

fn ask(_: net::Agent, _: net::Own) {
    net::web::get("x");
}
