//! Encode typed project results on the blocking worker before returning to Axum.
use super::{
    error::Error,
    state::{AppState, Work},
};
use axum::{
    http::header,
    response::{IntoResponse, Response},
};
use mime_guess::mime::APPLICATION_JSON;
use serde::Serialize;
use std::{marker::PhantomData, sync::Arc};

pub(super) type Reply<T> = Result<EncodedJson<T>, Error>;

/// Only `json` constructs these bytes, preserving the endpoint's declared output type.
pub(super) struct EncodedJson<T>(Vec<u8>, PhantomData<fn() -> T>);

impl<T> IntoResponse for EncodedJson<T> {
    fn into_response(self) -> Response {
        ([(header::CONTENT_TYPE, APPLICATION_JSON.as_ref())], self.0).into_response()
    }
}

pub(super) async fn json<T: Serialize + 'static>(
    state: Arc<AppState>,
    work: Work,
    operation: impl FnOnce(&AppState) -> anyhow::Result<T> + Send + 'static,
) -> Reply<T> {
    state
        .blocking(work, move |state| {
            let bytes = serde_json::to_vec(&operation(state)?)?;
            Ok(EncodedJson(bytes, PhantomData))
        })
        .await
}

/// Record the public action and run link even if the HTTP client disconnects during a write.
pub(super) async fn change<T: Serialize + 'static>(
    state: Arc<AppState>,
    operation: &'static str,
    perform: impl FnOnce(&AppState, &mut toolbox::activity::Target) -> anyhow::Result<T>
    + Send
    + 'static,
) -> Reply<T> {
    json(state, Work::Serial, move |state| {
        Ok(state.tools.journal.record(&state.directory, operation, |link| {
            perform(state, link).map_err(::error::Error::from)
        })?)
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::{AppState, Reply, Work, json};
    use axum::{body::to_bytes, response::IntoResponse as _};
    use download::Cache;
    use serde::{Serialize, Serializer, ser::Error as _};
    use std::sync::Arc;

    struct EncodingFailure(&'static str);

    impl Serialize for EncodingFailure {
        fn serialize<S: Serializer>(&self, _: S) -> Result<S::Ok, S::Error> {
            Err(S::Error::custom(self.0))
        }
    }

    #[tokio::test]
    async fn encoding_failures_keep_diagnostics_private() -> anyhow::Result<()> {
        let state =
            Arc::new(AppState::new(std::env::current_dir()?, Cache::locate()?, String::new()));
        let result: Reply<EncodingFailure> =
            json(state, Work::Read, |_| Ok(EncodingFailure("private data"))).await;
        let response = result.into_response();
        assert_eq!(response.status(), 500);
        let failure = response.extensions().get::<Arc<::error::Error>>();
        assert!(failure.and_then(|e| e.find::<serde_json::Error>()).is_some());
        let bytes = to_bytes(response.into_body(), 1024).await?;
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&bytes)?,
            serde_json::json!({"kind":"internal","message":"internal error"})
        );
        Ok(())
    }
}
