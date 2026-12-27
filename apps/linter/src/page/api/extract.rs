//! Decode syntax before lookup. Typed validation follows project or tool resolution.
use super::error::Error;
use ::error::Error as Failure;
use axum::{
    body::to_bytes,
    extract::{FromRequest, Request},
    http::Method,
};
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};
use std::error::Error as _;
use toolbox::decode_body;
use utoipa::PartialSchema;

const INVALID_JSON: &str = "request body must be valid JSON";

pub(crate) struct Payload(Value);

impl<S: Send + Sync> FromRequest<S> for Payload {
    type Rejection = Error;

    async fn from_request(req: Request, _: &S) -> Result<Self, Error> {
        if req.method() == Method::GET {
            return Ok(Self(Value::Null));
        }
        let delete = req.method() == Method::DELETE;
        let bytes = to_bytes(req.into_body(), 2 * 1024 * 1024).await.map_err(|error| {
            if error
                .source()
                .is_some_and(<dyn std::error::Error>::is::<http_body_util::LengthLimitError>)
            {
                Error(invalid_body("request exceeds 2 MiB").caused_by(error))
            } else {
                Error::from_cause(error)
            }
        })?;
        if delete && bytes.is_empty() {
            return Ok(Self(Value::Null));
        }
        serde_json::from_slice(&bytes).map(Self).map_err(|cause| {
            // EOF diagnostics only describe the unfinished JSON structure and location.
            let failure = if cause.is_eof() {
                invalid_body(&cause.to_string())
            } else {
                invalid_body(INVALID_JSON)
            };
            Error(failure.caused_by(cause))
        })
    }
}

impl Payload {
    pub(crate) fn arguments(self) -> Result<Map<String, Value>, Failure> {
        match self.0 {
            Value::Object(fields) => Ok(fields),
            _ => Err(invalid_body("tool arguments must be a JSON object")),
        }
    }

    pub(crate) fn decode<T: DeserializeOwned + PartialSchema>(self) -> Result<T, Failure> {
        decode_body(&self.0)
    }
}

fn invalid_body(message: &str) -> Failure {
    Failure::invalid_argument(message).field("body", message)
}

#[cfg(test)]
mod tests {
    use super::{INVALID_JSON, Payload};
    use ::error::Kind;
    use axum::{
        body::Body,
        extract::{FromRequest as _, Request},
    };
    use serde_json::json;
    use workflow::Start;

    #[tokio::test]
    async fn malformed_json_keeps_parser_diagnostics_private() -> anyhow::Result<()> {
        let request = Request::post("/").body(Body::from(r#"{"private": invalid}"#))?;
        let Err(error) = Payload::from_request(request, &()).await else {
            anyhow::bail!("accepted malformed JSON");
        };
        assert_eq!(error.0.kind, Kind::InvalidArgument);
        assert_eq!(error.0.message, INVALID_JSON);
        assert!(error.0.find::<serde_json::Error>().is_some());
        Ok(())
    }

    #[test]
    fn rejected_requests_name_fields_without_returning_values() -> anyhow::Result<()> {
        for (body, field) in [
            (json!({"name":"private"}), "request"),
            (json!({"name":"private","request":"start","human":true}), "human"),
            (json!({"name":"private","request":"start","bad\nkey":true}), "body"),
            (json!({"name":"design","request":"start","mode":["private"]}), "mode"),
            (json!("private"), "body"),
        ] {
            let Err(error) = Payload(body).decode::<Start>() else {
                anyhow::bail!("accepted invalid start request");
            };
            assert_eq!(error.kind, Kind::InvalidArgument);
            assert_eq!(error.details.fields[0].field, field);
            assert!(!json!(error).to_string().contains("private"));
            assert!(error.find::<serde_json::Error>().is_some());
        }
        Ok(())
    }
}
