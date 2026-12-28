use crate::{Details, Field, chain, find};
use serde::{Deserialize, Serialize};
use std::{borrow::Cow, fmt};

macro_rules! constructors {
    ($($name:ident => $kind:ident),+ $(,)?) => {$(
        #[doc = concat!("Build a [`Kind::", stringify!($kind), "`] error.")]
        pub fn $name(message: impl Into<String>) -> Self {
            Self::new(Kind::$kind, message)
        }
    )+};
}

/// The error that caused an [`ProjectError`].
type Source = Box<dyn std::error::Error + Send + Sync + 'static>;

/// A failure: its kind, its message, what a client acts on, and its cause.
#[derive(Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "utoipa", derive(utoipa::ToSchema))]
#[cfg_attr(feature = "utoipa", schema(as = Error))]
pub struct ProjectError {
    /// What kind of failure.
    pub kind: Kind,
    /// What went wrong, for people.
    pub message: String,
    /// A fixed machine string a client acts on: `stale_revision`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "utoipa", schema(value_type = Option<String>, nullable = false))]
    pub reason: Option<Cow<'static, str>>,
    /// The fields that failed and the reason's metadata.
    #[serde(default, skip_serializing_if = "Details::is_empty")]
    pub details: Details,
    /// The error that caused it: kept for logs, never sent.
    #[serde(skip)]
    source: Option<Source>,
}

impl ProjectError {
    /// A failure of `kind` saying `message`.
    pub fn new(kind: Kind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
            reason: None,
            details: Details::default(),
            source: None,
        }
    }

    constructors! {
    cancelled => Cancelled,
    unknown => Unknown,
    invalid_argument => InvalidArgument,
    deadline_exceeded => DeadlineExceeded,
    not_found => NotFound,
    already_exists => AlreadyExists,
    permission_denied => PermissionDenied,
    resource_exhausted => ResourceExhausted,
    failed_precondition => FailedPrecondition,
    aborted => Aborted,
    out_of_range => OutOfRange,
    unimplemented => Unimplemented,
    internal => Internal,
    unavailable => Unavailable,
    data_loss => DataLoss,
    unauthenticated => Unauthenticated,
    }

    /// Assign a stable machine reason.
    #[must_use]
    pub fn with_reason(mut self, reason: impl Into<Cow<'static, str>>) -> Self {
        self.reason = Some(reason.into());
        self
    }

    /// Report this error's public message against one input field.
    #[must_use]
    pub fn at(self, field: impl Into<String>) -> Self {
        let message = self.message.clone();
        self.field(field, message)
    }

    /// The same, with field `field` failing for `message`.
    #[must_use]
    pub fn field(mut self, field: impl Into<String>, message: impl Into<String>) -> Self {
        self.details.fields.push(Field { field: field.into(), message: message.into() });
        self
    }

    /// The same, with metadata `key` set to `value`.
    #[must_use]
    pub fn with(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.details.metadata.insert(key.into(), value.into());
        self
    }

    /// The same, caused by `source`.
    #[must_use]
    pub fn caused_by(mut self, source: impl Into<Source>) -> Self {
        self.source = Some(source.into());
        self
    }

    /// The same kind, reason and details, its message after `context`: what
    /// was being done. It is the cause.
    #[must_use]
    pub fn context(self, context: impl fmt::Display) -> Self {
        Self {
            kind: self.kind,
            message: format!("{context}: {}", self.message),
            reason: self.reason.clone(),
            details: self.details.clone(),
            source: None,
        }
        .caused_by(self)
    }

    /// The first `T` in its cause chain: a typed lookup.
    #[must_use]
    pub fn find<T: std::error::Error + 'static>(&self) -> Option<&T> {
        find(self)
    }
}

/// Its message; `{:#}` adds each cause after a `: `, but one the text says
/// already.
impl fmt::Display for ProjectError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if !f.alternate() {
            return f.write_str(&self.message);
        }
        let mut text = self.message.clone();
        for cause in chain(self).skip(1) {
            let said = cause.to_string();
            if !text.contains(&said) {
                text.push_str(": ");
                text.push_str(&said);
            }
        }
        f.write_str(&text)
    }
}

impl std::error::Error for ProjectError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(self.source.as_deref()?)
    }
}

impl Kind {
    /// Keep the original error private and expose only this classification.
    pub fn wrap(self, source: impl Into<Source>) -> crate::Error {
        self.message(self.as_str().replace('_', " ")).caused_by(source)
    }

    /// Build a public error from a classification and caller-safe message.
    pub fn message(self, message: impl Into<String>) -> crate::Error {
        crate::Error::new(self, message)
    }
}

/// What kind of failure an [`crate::Error`] is: `gRPC`'s status codes but `OK`.
#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    Hash,
    strum::IntoStaticStr,
    strum::VariantArray,
    Serialize,
    Deserialize,
)]
#[cfg_attr(feature = "utoipa", derive(utoipa::ToSchema))]
#[strum(serialize_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// The caller gave up (499).
    Cancelled,
    /// A failure nothing better describes (500).
    Unknown,
    /// Malformed input: a value failing its check (400).
    InvalidArgument,
    /// The work did not finish in time (504).
    DeadlineExceeded,
    /// What the input names is not kept (404).
    NotFound,
    /// What the input would create is kept already (409).
    AlreadyExists,
    /// Who is calling is known, but may not (403).
    PermissionDenied,
    /// A quota or rate limit is used up (429).
    ResourceExhausted,
    /// Well formed, but the current state refuses it (422).
    FailedPrecondition,
    /// A concurrent change won; trying again may work (409).
    Aborted,
    /// A value past its valid range (400).
    OutOfRange,
    /// Not done here (501).
    Unimplemented,
    /// This side failed: a bug, a broken invariant (500).
    Internal,
    /// A dependency is down or busy; trying again later may work (503).
    Unavailable,
    /// Data is lost or corrupt (500).
    DataLoss,
    /// Who is calling is not known (401).
    Unauthenticated,
}

impl Kind {
    /// Every public classification, in declaration order.
    pub const ALL: &'static [Self] = <Self as strum::VariantArray>::VARIANTS;

    /// Its name on the wire, as serde writes it: `not_found`.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        self.into()
    }

    /// Its HTTP status code.
    #[must_use]
    pub const fn http_status(self) -> u16 {
        match self {
            Self::Cancelled => 499,
            Self::Unknown | Self::Internal | Self::DataLoss => 500,
            Self::InvalidArgument | Self::OutOfRange => 400,
            Self::DeadlineExceeded => 504,
            Self::NotFound => 404,
            Self::AlreadyExists | Self::Aborted => 409,
            Self::PermissionDenied => 403,
            Self::ResourceExhausted => 429,
            Self::FailedPrecondition => 422,
            Self::Unimplemented => 501,
            Self::Unavailable => 503,
            Self::Unauthenticated => 401,
        }
    }
}

/// Its name on the wire ([`Kind::as_str`]).
impl fmt::Display for Kind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A layer's own error, as an [`ProjectError`]: what kind it is, and what a client
/// acts on. `?` turns it into an [`ProjectError`] saying what it says, kept whole as
/// the cause, so [`crate::is`] and [`crate::find`] see it again.
pub trait Classify: std::error::Error + Send + Sync + 'static {
    /// What kind of failure it is.
    fn kind(&self) -> Kind;

    /// The fixed machine string a client acts on, if any.
    fn reason(&self) -> Option<&'static str> {
        None
    }

    /// The fields that failed and metadata, if any.
    fn details(&self) -> Details {
        Details::default()
    }
}

/// A layer's error by its [`Classify`], kept as the cause.
impl<E: Classify> From<E> for ProjectError {
    fn from(error: E) -> Self {
        let mut out = Self::new(error.kind(), error.to_string());
        out.reason = error.reason().map(Cow::Borrowed);
        out.details = error.details();
        out.caused_by(error)
    }
}

// Retain diagnostic context when crossing a legacy anyhow boundary. Only an
// explicitly classified error can supply public text.
impl From<anyhow::Error> for ProjectError {
    fn from(cause: anyhow::Error) -> Self {
        let public = match cause.downcast_ref::<Self>() {
            Some(known) => {
                let mut public = Self::new(known.kind, known.message.clone());
                public.details = known.details.clone();
                public.reason.clone_from(&known.reason);
                public
            }
            None => Self::internal("internal error"),
        };
        // Ordinary boxing hides the outermost concrete type from std::error::Error.
        // Prefer typed lookup over the backtrace captured by anyhow.
        public.caused_by(cause.reallocate_into_boxed_dyn_error_without_backtrace())
    }
}
