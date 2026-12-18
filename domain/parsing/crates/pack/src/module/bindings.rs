//! Made from `package.wit`.
#![allow(missing_docs, clippy::all, clippy::pedantic, clippy::mem_forget, reason = "generated")]

// linter:allow once -- both ends of one contract name it, and neither may use the other
wit_bindgen::generate!({
    additional_derives: [PartialEq, Eq],
    path: "../../package.wit",
    world: "pack",
    pub_export_macro: true,
    default_bindings_module: "pack::module::bindings",
});
