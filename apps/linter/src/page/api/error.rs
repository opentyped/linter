//! Only explicitly public failures cross the HTTP boundary.
use ::error::{Error as Failure, Kind};
use axum::{
    Json,
    http::{HeaderValue, StatusCode, header::WWW_AUTHENTICATE},
    response::{IntoResponse, Response},
};
use mime_guess::mime::APPLICATION_JSON;
use std::{collections::BTreeMap, sync::Arc};
use utoipa::{
    IntoResponses, ToSchema,
    openapi::{Content, Ref, RefOr, ResponseBuilder, response::Response as Description},
};

#[derive(utoipa::OpenApi)]
#[openapi(components(schemas(::error::Error, ::error::Kind)))]
pub(crate) struct Error(pub Failure);

impl Error {
    pub(crate) fn statuses() -> serde_json::Value {
        Kind::ALL.iter().map(|kind| (kind.as_str(), kind.http_status())).collect()
    }

    pub(crate) fn unknown() -> Self {
        Self(Failure::not_found("unknown API route"))
    }

    pub(crate) fn from_cause(cause: impl Into<anyhow::Error>) -> Self {
        let cause: anyhow::Error = cause.into();
        Self(Failure::from(cause))
    }
}

impl IntoResponse for Error {
    fn into_response(self) -> Response {
        let status = StatusCode::from_u16(self.0.kind.http_status())
            .unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
        let mut response = (status, Json(&self.0)).into_response();
        if status == StatusCode::UNAUTHORIZED {
            response.headers_mut().insert(WWW_AUTHENTICATE, HeaderValue::from_static("Bearer"));
        }
        response.extensions_mut().insert(Arc::new(self.0));
        response
    }
}

impl IntoResponses for Error {
    fn responses() -> BTreeMap<String, RefOr<Description>> {
        [
            (Kind::InvalidArgument, "invalid_argument or out_of_range — correct the request"),
            (Kind::Unauthenticated, "unauthenticated — provide bearer credentials"),
            (
                Kind::PermissionDenied,
                "permission_denied — check access, host, origin, method and media type",
            ),
            (Kind::NotFound, "not_found — select an existing resource"),
            (
                Kind::AlreadyExists,
                "already_exists — choose another ID. aborted — refresh stale state",
            ),
            (Kind::FailedPrecondition, "failed_precondition — change project state first"),
            (Kind::ResourceExhausted, "resource_exhausted — quota or rate limit reached"),
            (Kind::Cancelled, "cancelled — caller cancelled the request"),
            (Kind::Internal, "internal, unknown or data_loss — server error"),
            (Kind::Unimplemented, "unimplemented — operation unsupported"),
            (Kind::Unavailable, "unavailable — retry when the dependency recovers"),
            (Kind::DeadlineExceeded, "deadline_exceeded — operation timed out"),
        ]
        .into_iter()
        .map(|(kind, description)| {
            let response = ResponseBuilder::new()
                .description(description)
                .content(
                    APPLICATION_JSON.as_ref(),
                    Content::new(Some(Ref::from_schema_name(Failure::name()))),
                )
                .into();
            (kind.http_status().to_string(), response)
        })
        .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::{Error, Failure, WWW_AUTHENTICATE};
    use anyhow::Context as _;
    use axum::{body::to_bytes, response::IntoResponse as _};
    use serde_json::json;
    use std::sync::Arc;
    use utoipa::IntoResponses as _;

    #[tokio::test]
    async fn bearer_challenge_keeps_the_cause_private() -> anyhow::Result<()> {
        let failure =
            Failure::unauthenticated("sign in").caused_by(std::io::Error::other("private"));
        let response = Error(failure).into_response();
        assert_eq!(response.status(), 401);
        assert_eq!(response.headers()[WWW_AUTHENTICATE], "Bearer");
        let kept = response.extensions().get::<Arc<Failure>>().context("missing failure")?;
        assert_eq!(kept.find::<std::io::Error>().context("missing cause")?.to_string(), "private");
        let bytes = to_bytes(response.into_body(), 1024).await?;
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&bytes)?,
            json!({"kind":"unauthenticated","message":"sign in"})
        );
        let cancelled = Error(Failure::cancelled("gone")).into_response();
        assert_eq!(cancelled.status(), 499);
        assert!(!cancelled.headers().contains_key(WWW_AUTHENTICATE));
        Ok(())
    }

    #[tokio::test]
    async fn unclassified_io_is_only_available_to_the_server() -> anyhow::Result<()> {
        let response = Error::from_cause(std::io::Error::other("secret path")).into_response();
        assert_eq!(response.status(), 500);
        let kept = response.extensions().get::<Arc<Failure>>().context("missing failure")?;
        assert!(kept.find::<std::io::Error>().is_some());
        let bytes = to_bytes(response.into_body(), 1024).await?;
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&bytes)?,
            json!({"kind":"internal","message":"internal error"})
        );
        Ok(())
    }

    #[test]
    fn every_error_status_documents_the_json_body() {
        let responses = json!(Error::responses());
        for kind in ::error::Kind::ALL {
            let status = kind.http_status().to_string();
            assert_eq!(
                responses[&status]["content"]["application/json"]["schema"]["$ref"],
                "#/components/schemas/Error",
                "{status}"
            );
        }
        assert_eq!(Error(Failure::failed_precondition("wait")).into_response().status(), 422);
    }
}
