//! Made from `rule.wit`.
#![allow(missing_docs, clippy::all, clippy::pedantic, reason = "generated")]

wasmtime::component::bindgen!({
    path: ["../../../parsing/package.wit", "../../rule.wit"],
    world: "opentyped:linter/rule",
    with: { "opentyped:packages/manifests": packager::manifests },
});
