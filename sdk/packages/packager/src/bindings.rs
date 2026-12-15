//! Made from `wit/package.wit`.
#![allow(missing_docs, clippy::all, clippy::pedantic, reason = "generated")]

wasmtime::component::bindgen!({
    path: "../wit",
    world: "packager",
    additional_derives: [PartialEq, Eq],
});
