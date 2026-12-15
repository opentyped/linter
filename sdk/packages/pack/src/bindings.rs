//! Made from `wit/package.wit`.
#![allow(missing_docs, clippy::all, clippy::pedantic, clippy::mem_forget, reason = "generated")]

wit_bindgen::generate!({
    additional_derives: [PartialEq, Eq],
    path: "../wit",
    world: "packager",
    pub_export_macro: true,
    default_bindings_module: "pack::bindings",
});
