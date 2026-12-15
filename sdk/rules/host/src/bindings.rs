//! Made from `wit/rule.wit`.
#![allow(missing_docs, clippy::all, clippy::pedantic, reason = "generated")]

wasmtime::component::bindgen!({
    path: ["../../packages/wit", "../wit"],
    world: "opentyped:linter/rule",
    with: { "opentyped:packages/manifests": packager::manifests },
});
