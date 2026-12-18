/// What packages code of a package can name besides its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Visibility {
    /// Those its manifest needs.
    Declared,
    /// Those, and what they need: names do not say which package they are of.
    Transitive,
    /// Those of its workspace too.
    Workspace,
    /// Those that manifests above it need too, as they are installed in directories above.
    Installed,
}
