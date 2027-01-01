//! Only a missing selection allows resolution to continue.
use anyhow::Error;
use error::Kind;

pub(crate) fn missing(error: &Error) -> bool {
    error.downcast_ref::<error::Error>().is_some_and(|failure| failure.kind == Kind::NotFound)
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::{Context as _, Result};
    use error::ResultExt as _;

    #[test]
    fn only_a_typed_miss_is_optional() -> Result<()> {
        let miss = anyhow::anyhow!(Kind::NotFound.message("unknown name")).context("lookup");
        assert!(missing(&miss));
        assert_eq!(Err::<(), _>(miss).optional()?, None);
        let known = anyhow::anyhow!(Kind::Aborted.message("refresh")).context("private");
        assert!(!missing(&known));
        let error = Err::<(), _>(known).optional().err().context("expected a failure")?;
        assert_eq!(error.kind, Kind::Aborted);
        let failure = anyhow::anyhow!("private");
        assert!(!missing(&failure));
        let unknown = Err::<(), _>(failure).optional().err().context("expected a failure")?;
        assert_eq!(unknown.message, "internal error");
        Ok(())
    }
}
