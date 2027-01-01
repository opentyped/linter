use crate::Kind;
#[doc(hidden)]
#[must_use]
pub fn __bail(
    kind: Kind,
    message: String,
    reason: Option<&'static str>,
    field: Option<String>,
) -> crate::Error {
    let mut error = match field {
        Some(field) => crate::Error::new(kind, format!("{field}: {message}")).field(field, message),
        None => crate::Error::new(kind, message),
    };
    if let Some(reason) = reason {
        error = error.with_reason(reason);
    }
    error
}

/// Returns early with an [`crate::Error`] of kind `$kind` (a [`crate::Kind`] variant's
/// name), its message formatted as `format!` does; or with any error value
/// (`bail!(rpc::Error::Timeout(..))`), converted by `Into` as `?` does.
/// After the kind, `reason = ".."` sets the reason and `field = expr` the
/// field that failed (in this order); with a field the message is
/// `"{field}: {message}"` and the field says `message`.
///
#[macro_export]
macro_rules! bail {
    ($kind:ident, reason = $reason:expr, field = $field:expr, $($message:tt)+) => {
        $crate::bail!(@build $kind, ::core::option::Option::Some($reason), ::core::option::Option::Some(::std::string::String::from($field)), $($message)+)
    };
    ($kind:ident, reason = $reason:expr, $($message:tt)+) => {
        $crate::bail!(@build $kind, ::core::option::Option::Some($reason), ::core::option::Option::None, $($message)+)
    };
    ($kind:ident, field = $field:expr, $($message:tt)+) => {
        $crate::bail!(@build $kind, ::core::option::Option::None, ::core::option::Option::Some(::std::string::String::from($field)), $($message)+)
    };
    (@build $kind:ident, $reason:expr, $field:expr, $($message:tt)+) => {
        return ::core::result::Result::Err(::core::convert::Into::into($crate::__bail(
            $crate::Kind::$kind,
            ::std::format!($($message)+),
            $reason,
            $field,
        )))
    };
    ($kind:ident, $($message:tt)+) => {
        return ::core::result::Result::Err(::core::convert::Into::into($crate::Error::new(
            $crate::Kind::$kind,
            ::std::format!($($message)+),
        )))
    };
    ($error:expr $(,)?) => {
        return ::core::result::Result::Err(::core::convert::Into::into($error))
    };
}

/// If the condition fails, pass the remaining arguments to [`bail!`].
/// A successful check skips all error arguments.
///
/// ```
/// fn validate_limit(limit: u32) -> error::Result<()> {
///     error::ensure!(limit > 0, InvalidArgument, field = "limit", "must be positive");
///     Ok(())
/// }
///
/// let error = validate_limit(0).unwrap_err().context("save");
/// assert_eq!(error.message, "save: limit: must be positive");
/// assert_eq!(error.details.fields[0].field, "limit");
/// assert_eq!(error.details.fields[0].message, "must be positive");
/// ```
#[macro_export]
macro_rules! ensure {
    ($condition:expr, $kind:ident, $($message:tt)+) => {
        if !$condition {
            $crate::bail!($kind, $($message)+);
        }
    };
    ($condition:expr, $error:expr $(,)?) => {
        if !$condition {
            $crate::bail!($error);
        }
    };
}

/// Branches on which error is in a cause chain, as `match` does on a value:
/// each arm names a type, a pattern of it and an optional guard; the first arm
/// whose type [`crate::find`] gets, matching its pattern and guard, runs. The `_` arm
/// is required and comes last. It is an `if`/`else` chain, so it gives a
/// value, and `return` and `?` in an arm leave the enclosing function. It
/// takes the error itself (`*error` for a reference); a pattern binds by
/// reference.
///
#[macro_export]
macro_rules! on {
    ($error:expr, { $($arms:tt)* }) => {{
        let error = &$error;
        $crate::on!(@arm error; $($arms)*)
    }};
    (@arm $error:ident; _ => $body:expr $(,)?) => { $body };
    (@arm $error:ident; $type:ty as $pattern:pat $(if $guard:expr)? => $body:expr, $($rest:tt)*) => {
        if let ::core::option::Option::Some($pattern) = $crate::find::<$type>($error) $(&& ($guard))? {
            $body
        } else {
            $crate::on!(@arm $error; $($rest)*)
        }
    };
}
