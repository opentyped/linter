//! Made from `package.wit`.
#![allow(missing_docs, clippy::all, clippy::pedantic, clippy::mem_forget, reason = "generated")]

wit_bindgen::generate!({
    additional_derives: [PartialEq, Eq],
    path: "../../package.wit",
    world: "pack",
    pub_export_macro: true,
    default_bindings_module: "pack::guest::bindings",
});
