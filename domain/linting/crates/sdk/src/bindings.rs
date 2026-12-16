//! Made from `rule.wit`.
#![allow(missing_docs, clippy::all, clippy::pedantic, clippy::mem_forget, reason = "generated")]

// linter:allow once -- both ends of one contract name it, and neither may use the other
wit_bindgen::generate!({
    path: ["../../../parsing/package.wit", "../../rule.wit"],
    world: "opentyped:linter/rule",
    generate_all,
    pub_export_macro: true,
    default_bindings_module: "sdk::bindings",
});
