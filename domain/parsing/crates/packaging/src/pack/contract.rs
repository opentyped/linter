//! What a pack answers, as `package.wit` says it: its records, and the worlds it is asked through.
#![allow(missing_docs, clippy::all, clippy::pedantic, reason = "generated")]

pub(crate) use aliaser::opentyped::packages::aliases;
pub(crate) use packager::opentyped::packages::manifests;

/// What each name a module imports of the contract starts with: `opentyped:packages/manifests@0.4.0`.
pub(crate) const PACKAGE: &str = "opentyped:packages/";

/// The version of the contract, which each name a module imports of it ends with, after an `@`.
pub(crate) const VERSION: &str = "0.4.0";

/// The names of what a module built for `packager` exports: what else a pack exports is how it
/// reads alias files.
pub(crate) const PACKAGER: [&str; 3] = ["manifest", "workspace", "fits"];

pub(crate) mod packager {
    // linter:allow once -- both ends of one contract name it, and neither may use the other
    wasmtime::component::bindgen!({
        path: "../../package.wit",
        world: "packager",
        additional_derives: [PartialEq, Eq],
    });
}

pub(crate) mod aliaser {
    wasmtime::component::bindgen!({
        path: "../../package.wit",
        world: "aliaser",
        additional_derives: [PartialEq, Eq],
    });
}
