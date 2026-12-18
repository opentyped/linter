//! The contract between a rule and the linter, `rule.wit`, as wit-bindgen makes it.
#![allow(missing_docs, clippy::all, clippy::pedantic, clippy::mem_forget, reason = "generated")]

// linter:allow once -- both ends of one contract name it, and neither may use the other
wit_bindgen::generate!({
    path: "../../rule.wit",
    world: "opentyped:linter/rule",
    generate_all,
    pub_export_macro: true,
    default_bindings_module: "sdk::contract",
});
