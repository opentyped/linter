/// A kind of line at the top of a spec: in its one form, the lines go by section, in this order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Section {
    /// `language`.
    Languages,
    /// `rule` and `architect`.
    Rules,
    /// `tests` and `ignore`.
    Scopes,
    /// `connect`.
    Connections,
    /// The checks.
    Checks,
    /// `layer`.
    Layers,
}
