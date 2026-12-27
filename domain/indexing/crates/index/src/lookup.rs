//! Only a missing selection allows resolution to continue.
use anyhow::{Error, Result};
use error::{Kind, ResultExt as _};

pub(crate) fn missing(error: &Error) -> bool {
    error.downcast_ref::<error::Error>().is_some_and(|failure| failure.kind == Kind::NotFound)
}

pub(crate) fn optional<T>(result: Result<T>) -> Result<Option<T>> {
    Ok(result.optional()?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::Context as _;

    #[test]
    fn only_a_typed_miss_is_optional() -> Result<()> {
        let miss = anyhow::anyhow!(Kind::NotFound.message("unknown name")).context("lookup");
        assert_eq!(optional::<()>(Err(miss))?, None);
        let known = anyhow::anyhow!(Kind::Aborted.message("refresh")).context("private");
        let error = optional::<()>(Err(known)).err().context("expected a failure")?;
        assert_eq!(error::Error::from(error).kind, Kind::Aborted);
        let unknown =
            optional::<()>(Err(anyhow::anyhow!("private"))).err().context("expected a failure")?;
        assert_eq!(error::Error::from(unknown).message, "internal error");
        Ok(())
    }
}
