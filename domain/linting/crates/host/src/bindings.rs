//! Made from `rule.wit`.
#![allow(missing_docs, clippy::all, clippy::pedantic, reason = "generated")]

wasmtime::component::bindgen!({
    path: "../../rule.wit",
    world: "opentyped:linter/rule",
});
