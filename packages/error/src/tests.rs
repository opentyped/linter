use serde_json::json;

use super::{Classify, Context, Details, Error, Kind, Result, ResultExt, Wrap, is};
use std::fmt;

fn failure<T>(result: Result<T>) -> anyhow::Result<Error> {
    result.err().ok_or_else(|| anyhow::anyhow!("operation succeeded unexpectedly"))
}

#[test]
fn at_preserves_the_reason_and_names_the_input() {
    let error = Error::invalid_argument("expected a number")
        .with_reason("invalid_count")
        .with("minimum", "1")
        .at("count");
    assert_eq!(error.reason.as_deref(), Some("invalid_count"));
    assert_eq!(error.details.metadata["minimum"], "1");
    assert_eq!(error.details.fields[0].field, "count");
    assert_eq!(error.details.fields[0].message, error.message);
}

#[test]
fn optional_takes_only_not_found_as_none() -> anyhow::Result<()> {
    let found: Result<u8> = Ok(1);
    assert_eq!(found.optional()?, Some(1));
    let missing: Result<u8> = Err(Error::not_found("no wallet"));
    assert_eq!(missing.optional()?, None);
    let failed: Result<u8> = Err(Error::internal("the store failed"));
    assert_eq!(failure(failed.optional())?.kind, Kind::Internal);
    Ok(())
}

#[test]
fn the_body_has_each_part_only_when_set() -> anyhow::Result<()> {
    let plain = serde_json::to_value(Error::not_found("no such wallet"))?;
    assert_eq!(plain, json!({"kind": "not_found", "message": "no such wallet"}));
    let full = Error::invalid_argument("bad input")
        .with_reason("weak_password")
        .field("password", "at least 12 characters")
        .with("min", "12");
    assert_eq!(
        serde_json::to_value(&full)?,
        json!({
            "kind": "invalid_argument",
            "message": "bad input",
            "reason": "weak_password",
            "details": {
                "fields": [{"field": "password", "message": "at least 12 characters"}],
                "metadata": {"min": "12"},
            },
        })
    );
    Ok(())
}

#[test]
fn constructors_match_wire_names_and_http_statuses() -> serde_json::Result<()> {
    fn verify(error: &Error, kind: Kind, status: u16, name: &str) -> serde_json::Result<()> {
        assert_eq!(error.kind, kind);
        assert_eq!(error.message, "failed");
        assert_eq!(kind.http_status(), status);
        assert_eq!(kind.as_str(), name);
        assert_eq!(kind.to_string(), name);
        assert_eq!(serde_json::to_value(kind)?, name);
        Ok(())
    }
    macro_rules! check {
        ($kind:ident, $constructor:ident, $status:literal) => {
            verify(&Error::$constructor("failed"), Kind::$kind, $status, stringify!($constructor))?
        };
    }
    check!(Cancelled, cancelled, 499);
    check!(Unknown, unknown, 500);
    check!(InvalidArgument, invalid_argument, 400);
    check!(DeadlineExceeded, deadline_exceeded, 504);
    check!(NotFound, not_found, 404);
    check!(AlreadyExists, already_exists, 409);
    check!(PermissionDenied, permission_denied, 403);
    check!(ResourceExhausted, resource_exhausted, 429);
    check!(FailedPrecondition, failed_precondition, 422);
    check!(Aborted, aborted, 409);
    check!(OutOfRange, out_of_range, 400);
    check!(Unimplemented, unimplemented, 501);
    check!(Internal, internal, 500);
    check!(Unavailable, unavailable, 503);
    check!(DataLoss, data_loss, 500);
    check!(Unauthenticated, unauthenticated, 401);
    Ok(())
}

#[test]
fn a_body_parses_back_the_same() -> anyhow::Result<()> {
    let body = json!({
        "kind": "permission_denied",
        "message": "no",
        "reason": "missing_scope",
        "details": {"metadata": {"scope": "wallets:read"}},
    });
    let error: Error = serde_json::from_value(body.clone())?;
    assert_eq!(error.kind, Kind::PermissionDenied);
    assert_eq!(error.reason.as_deref(), Some("missing_scope"));
    assert_eq!(serde_json::to_value(&error)?, body);
    Ok(())
}

#[test]
fn a_wrapped_error_keeps_its_cause_and_never_sends_it() -> anyhow::Result<()> {
    let cause = std::io::Error::other("disk gone");
    let error = Error::unavailable("store down").caused_by(cause);
    assert_eq!(error.to_string(), "store down");
    assert_eq!(format!("{error:#}"), "store down: disk gone");
    let source =
        std::error::Error::source(&error).ok_or_else(|| anyhow::anyhow!("missing cause"))?;
    assert!(source.is::<std::io::Error>());
    assert_eq!(
        serde_json::to_value(&error)?,
        json!({"kind": "unavailable", "message": "store down"})
    );
    Ok(())
}

#[derive(Debug, PartialEq, Eq)]
enum Amount {
    Negative,
    Precision(u32),
}

impl fmt::Display for Amount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Negative => f.write_str("amount must not be negative"),
            Self::Precision(digits) => write!(f, "at most {digits} decimals"),
        }
    }
}

impl std::error::Error for Amount {}

impl Classify for Amount {
    fn kind(&self) -> Kind {
        Kind::InvalidArgument
    }

    fn details(&self) -> Details {
        Details { metadata: [("unit".into(), "USD".into())].into(), ..Details::default() }
    }

    fn reason(&self) -> Option<&'static str> {
        Some(match self {
            Self::Negative => "negative_amount",
            Self::Precision(_) => "amount_precision",
        })
    }
}

fn parse(text: &str) -> Result<u32, Amount> {
    if text.starts_with('-') {
        return Err(Amount::Negative);
    }
    Err(Amount::Precision(8))
}

fn price(text: &str) -> Result<u32> {
    parse(text).context("reading the price")
}

#[test]
fn a_layer_error_keeps_its_kind_through_context_and_is_found_again() -> anyhow::Result<()> {
    let error = failure(price("-1"))?;
    assert_eq!(error.kind, Kind::InvalidArgument);
    assert_eq!(error.reason.as_deref(), Some("negative_amount"));
    assert_eq!(error.to_string(), "reading the price: amount must not be negative");
    assert_eq!(format!("{error:#}"), "reading the price: amount must not be negative");
    assert_eq!(error.details, Amount::Negative.details());
    assert!(is(&error, &Amount::Negative));
    assert!(!is(&error, &Amount::Precision(8)));
    let other = failure(price("1"))?;
    assert_eq!(other.find::<Amount>(), Some(&Amount::Precision(8)));
    let boxed: Box<dyn std::error::Error + Send + Sync> = Box::new(other);
    assert!(is(boxed.as_ref(), &Amount::Precision(8)));
    Ok(())
}

#[test]
fn a_foreign_error_is_wrapped_with_its_kind_and_kept() -> anyhow::Result<()> {
    let read: Result<(), _> = Err(std::io::Error::other("disk gone"));
    let error = failure(read.wrap(Kind::Unavailable).context("reading"))?;
    assert_eq!(error.kind, Kind::Unavailable);
    assert_eq!(error.to_string(), "reading: unavailable");
    assert!(error.find::<std::io::Error>().is_some());
    Ok(())
}

fn act(error: &Error) -> String {
    let label = crate::on!(*error, {
        Amount as Amount::Precision(digits) if *digits > 10 => "too fine",
        Amount as Amount::Precision(_) => "precision",
        std::io::Error as io if io.kind() == std::io::ErrorKind::NotFound => "missing",
        Amount as _ => "amount",
        _ => "other",
    });
    format!("{label} ({})", error.kind.http_status())
}

#[test]
fn on_takes_the_first_arm_whose_type_pattern_and_guard_match() -> anyhow::Result<()> {
    assert_eq!(act(&Error::from(Amount::Precision(11))), "too fine (400)");
    assert_eq!(act(&failure(price("1"))?), "precision (400)");
    assert_eq!(act(&failure(price("-1"))?), "amount (400)");
    let missing: Result<(), _> = Err(std::io::Error::from(std::io::ErrorKind::NotFound));
    assert_eq!(act(&failure(missing.wrap(Kind::NotFound))?), "missing (404)");
    assert_eq!(act(&Error::internal("x")), "other (500)");
    Ok(())
}

#[test]
fn wrapping_an_error_says_each_cause_once() -> anyhow::Result<()> {
    let inner = Error::not_found("no wallet");
    let wrapped = Kind::Internal.wrap(inner);
    assert_eq!(wrapped.message, "internal");
    assert_eq!(format!("{wrapped:#}"), "internal: no wallet");
    let parsed = "x".parse::<u8>();
    let error = failure(
        parsed
            .wrap(Kind::InvalidArgument)
            .with_kind(Kind::OutOfRange)
            .with_reason("bad_number")
            .field("count", "not a number"),
    )?;
    assert_eq!(error.kind, Kind::OutOfRange);
    assert_eq!(error.reason.as_deref(), Some("bad_number"));
    assert_eq!(error.details.fields[0].field, "count");
    assert!(error.find::<std::num::ParseIntError>().is_some());
    Ok(())
}

#[test]
fn bail_takes_a_reason_and_a_field() -> anyhow::Result<()> {
    fn check(index: usize, ok: bool) -> Result<()> {
        crate::ensure!(ok, InvalidArgument, field = format!("items.{index}.id"), "required");
        crate::bail!(NotFound, reason = "gone", "item {index} is gone");
    }
    let error = failure(check(2, false))?;
    assert_eq!(error.message, "items.2.id: required");
    assert_eq!(error.details.fields[0].message, "required");
    assert_eq!(error.reason, None);
    let gone = failure(check(3, true))?;
    assert_eq!((gone.kind, gone.reason.as_deref()), (Kind::NotFound, Some("gone")));
    Ok(())
}

#[test]
fn a_missing_value_is_internal() -> anyhow::Result<()> {
    let error = failure(None::<u8>.context("no tip"))?;
    assert_eq!(error.kind, Kind::Internal);
    assert_eq!(error.message, "no tip");
    Ok(())
}

#[test]
fn anyhow_keeps_private_context_and_cause_off_the_wire() -> anyhow::Result<()> {
    let cause =
        anyhow::Error::new(std::io::Error::other("private path")).context("private operation");
    let error = Error::from(cause);
    assert_eq!(error.kind, Kind::Internal);
    assert!(error.find::<std::io::Error>().is_some());
    let diagnostic = format!("{error:#}");
    assert!(diagnostic.contains("private operation"));
    assert!(diagnostic.contains("private path"));
    assert!(!error.to_string().contains("private"));
    assert!(!serde_json::to_string(&error)?.contains("private"));
    Ok(())
}

#[test]
fn anyhow_preserves_a_classified_body_and_its_original_cause() -> anyhow::Result<()> {
    let public = Error::from(Amount::Negative);
    let body = serde_json::to_value(&public)?;
    let error = Error::from(anyhow::Error::new(public).context("private operation"));
    assert_eq!(serde_json::to_value(&error)?, body);
    assert!(is(&error, &Amount::Negative));
    assert!(format!("{error:#}").contains("private operation"));
    Ok(())
}

#[test]
fn direct_anyhow_causes_keep_their_concrete_type() -> anyhow::Result<()> {
    use std::io::{Error as IoError, ErrorKind};
    let cause = IoError::new(ErrorKind::PermissionDenied, "private filename");
    let error = Error::from(anyhow::Error::new(cause));
    assert_eq!(error.kind, Kind::Internal);
    assert_eq!(error.find::<IoError>().map(IoError::kind), Some(ErrorKind::PermissionDenied));
    assert!(!serde_json::to_string(&error)?.contains("private"));
    let domain = Error::from(anyhow::Error::new(Amount::Negative));
    assert!(is(&domain, &Amount::Negative));
    Ok(())
}
