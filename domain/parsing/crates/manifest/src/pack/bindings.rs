//! Made from `package.wit`.
#![allow(missing_docs, clippy::all, clippy::pedantic, reason = "generated")]

wasmtime::component::bindgen!({
    path: "../../package.wit",
    world: "packager",
    additional_derives: [PartialEq, Eq],
});

pub(crate) mod aliaser {
    wasmtime::component::bindgen!({
        path: "../../package.wit",
        world: "aliaser",
        additional_derives: [PartialEq, Eq],
    });
}
