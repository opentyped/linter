//! Made from `rule.wit`.
#![allow(missing_docs, clippy::all, clippy::pedantic, clippy::mem_forget, reason = "generated")]

// linter:allow once -- both ends of one contract name it, and neither may use the other
wit_bindgen::generate!({
    path: "../../rule.wit",
    world: "opentyped:linter/rule",
    generate_all,
    pub_export_macro: true,
    default_bindings_module: "sdk::bindings",
});

/// A level as the spec writes it: `domain`.
impl std::fmt::Display for opentyped::linter::files::Level {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(match self {
            Self::Std => "std",
            Self::External => "external",
            Self::Domain => "domain",
            Self::Entrypoint => "entrypoint",
        })
    }
}
