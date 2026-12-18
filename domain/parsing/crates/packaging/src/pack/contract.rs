//! What a pack answers, as `package.wit` says it: its records, and the worlds it is asked through.
#![allow(missing_docs, clippy::all, clippy::pedantic, reason = "generated")]

// linter:allow once -- both ends of one contract name it, and neither may use the other
wasmtime::component::bindgen!({
    path: "../../package.wit",
    world: "packager",
    additional_derives: [PartialEq, Eq],
});

/// The names of what a module built for `packager` exports: what else a pack exports is how it
/// reads alias files.
pub(crate) const PACKAGER: [&str; 3] = ["manifest", "workspace", "fits"];

pub(crate) mod aliaser {
    wasmtime::component::bindgen!({
        path: "../../package.wit",
        world: "aliaser",
        additional_derives: [PartialEq, Eq],
    });
}
