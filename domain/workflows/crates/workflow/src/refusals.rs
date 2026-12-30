/// Invalid run identifiers use the field name from the caller's contract.
#[must_use]
pub fn invalid_run_id(field: &str) -> error::Error {
    error::Error::invalid_argument("expected a positive run ID")
        .field(field, "must be a positive integer")
}
