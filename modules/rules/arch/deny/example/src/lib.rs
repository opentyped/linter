use crate::wallet::db::get;
use diesel::prelude::*;
use serde::Serialize;

use std::collections::*;
use std::io::*;

#[cfg(test)]
use std::env;

#[cfg(all(unix, test))]
fn home() {
    std::env::vars();
}

#[cfg(all(unix, not(test)))]
fn temp() {
    std::env::temp_dir();
}

fn read() {
    std::fs::read("a");
    std::fsync();
}
