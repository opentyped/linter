//! Made from `wit/rule.wit`.
#![allow(missing_docs, clippy::all, clippy::pedantic, reason = "generated")]

wit_bindgen::generate!({
    path: "../wit",
    world: "rule",
    pub_export_macro: true,
    default_bindings_module: "kit::bindings",
});
