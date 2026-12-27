use crate::{Error, Kind};
use std::fmt;
/// `Result` with [`Error`].
pub type Result<T, E = Error> = std::result::Result<T, E>;

/// What was being done, added to a failure as [`Error::context`] does.
pub trait Context<T> {
    /// The failure as an [`Error`], its message after `context`.
    ///
    /// # Errors
    /// The failure, with `context`.
    fn context(self, context: impl fmt::Display) -> Result<T>;

    /// The same, `context` made only on failure.
    ///
    /// # Errors
    /// The failure, with `context`.
    fn with_context<C: fmt::Display>(self, context: impl FnOnce() -> C) -> Result<T>;
}

impl<T, E: Into<Error>> Context<T> for std::result::Result<T, E> {
    fn context(self, context: impl fmt::Display) -> Result<T> {
        self.map_err(|error| error.into().context(context))
    }

    fn with_context<C: fmt::Display>(self, context: impl FnOnce() -> C) -> Result<T> {
        self.map_err(|error| error.into().context(context()))
    }
}

/// A missing value: internal, saying `context`. A value a caller asked for
/// and is not kept is [`Error::not_found`], built where that is known.
impl<T> Context<T> for Option<T> {
    fn context(self, context: impl fmt::Display) -> Result<T> {
        self.ok_or_else(|| Error::internal(context.to_string()))
    }

    fn with_context<C: fmt::Display>(self, context: impl FnOnce() -> C) -> Result<T> {
        self.ok_or_else(|| Error::internal(context().to_string()))
    }
}

/// A foreign error (`std::io`, `reqwest`, `serde_json`, ...) as an [`Error`]
/// of the kind only the place it happens knows: [`Error::wrap`], kept as the
/// cause.
pub trait Wrap<T> {
    /// The failure as an [`Error`] of `kind`, keeping the cause private.
    ///
    /// # Errors
    /// The failure, wrapped.
    fn wrap(self, kind: Kind) -> Result<T>;
}

impl<T, E: std::error::Error + Send + Sync + 'static> Wrap<T> for std::result::Result<T, E> {
    fn wrap(self, kind: Kind) -> Result<T> {
        self.map_err(|error| Error::wrap(kind, error))
    }
}

/// [`Error`]'s builders on a `Result` whose error converts into one: the
/// error converted (`?`'s way), then built on; an `Ok` untouched.
pub trait ResultExt<T> {
    /// The error with `reason`: [`Error::with_reason`].
    ///
    /// # Errors
    /// The error, with `reason`.
    fn with_reason(self, reason: &'static str) -> Result<T>;

    /// The error with field `field` failing for `why`: [`Error::field`].
    ///
    /// # Errors
    /// The error, with the field.
    fn field(self, field: impl Into<String>, why: impl Into<String>) -> Result<T>;

    /// The error of kind `kind`, all else kept: a replacement kind.
    ///
    /// # Errors
    /// The error, of `kind`.
    fn with_kind(self, kind: Kind) -> Result<T>;

    /// `None` for a [`Kind::NotFound`] error: a missing row the caller takes
    /// as normal.
    ///
    /// # Errors
    /// Any other error, unchanged.
    fn optional(self) -> Result<Option<T>>;
}

impl<T, E: Into<Error>> ResultExt<T> for std::result::Result<T, E> {
    fn with_reason(self, reason: &'static str) -> Result<T> {
        self.map_err(|error| error.into().with_reason(reason))
    }

    fn field(self, field: impl Into<String>, why: impl Into<String>) -> Result<T> {
        self.map_err(|error| error.into().field(field, why))
    }

    fn with_kind(self, kind: Kind) -> Result<T> {
        self.map_err(|error| {
            let mut error = error.into();
            error.kind = kind;
            error
        })
    }

    fn optional(self) -> Result<Option<T>> {
        match self.map_err(Into::into) {
            Ok(value) => Ok(Some(value)),
            Err(error) if error.kind == Kind::NotFound => Ok(None),
            Err(error) => Err(error),
        }
    }
}
