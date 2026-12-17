use std::time::Duration;

use anyhow::{Context as _, Error, Result, anyhow};
use serde_json::{Value, json};
use ureq::{
    Agent,
    http::{
        StatusCode,
        header::{AUTHORIZATION, CONTENT_TYPE, RETRY_AFTER},
    },
};

use crate::Answer;

/// How long one answer may take: those that think first take minutes.
const PATIENCE: Duration = Duration::from_mins(5);

/// How often it is asked again when it has no time, or is not reached.
const AGAIN: u32 = 4;

/// The largest answer that is read.
const LIMIT: u64 = 16 * 1024 * 1024;

/// One, and the model that is to answer.
#[derive(Clone)]
pub struct Endpoint {
    url: String,
    key: Option<String>,
    model: String,
    agent: Agent,
}

/// Why it did not answer, and after how many seconds it may.
enum Failure {
    Later(Error, Option<u64>),
    Never(Error),
}

impl Endpoint {
    /// The one at `url`, without `/chat/completions`, asked as who has this `key`.
    #[must_use]
    pub fn new(url: &str, key: Option<String>, model: &str) -> Self {
        let config = Agent::config_builder().http_status_as_error(false);
        let agent = config.timeout_global(Some(PATIENCE)).build().into();
        Self { url: url.trim_end_matches('/').to_owned(), key, model: model.to_owned(), agent }
    }

    /// What is said next after `messages`, by who may call `tools`: both as the endpoint has them. It `waits` as
    /// long as it is told before it asks again.
    ///
    /// # Errors
    ///
    /// When it does not answer, or refuses to.
    pub fn answer(
        &self,
        messages: &[Value],
        tools: &[Value],
        waits: &dyn Fn(Duration),
    ) -> Result<Answer> {
        let mut asked = json!({ "model": self.model, "messages": messages });
        if !tools.is_empty() {
            asked["tools"] = json!(tools);
        }
        let asked = serde_json::to_vec(&asked)?;
        let mut times = 0;
        loop {
            times += 1;
            match self.ask(&asked) {
                Ok(answer) => return Ok(answer),
                Err(Failure::Later(_, after)) if times < AGAIN => {
                    waits(Duration::from_secs(after.unwrap_or(1 << times).min(60)));
                }
                Err(Failure::Later(error, _) | Failure::Never(error)) => {
                    return Err(error)
                        .with_context(|| format!("asking {} of {}", self.model, self.url));
                }
            }
        }
    }

    fn ask(&self, asked: &[u8]) -> Result<Answer, Failure> {
        let mut request = self.agent.post(format!("{}/chat/completions", self.url));
        // linter:allow once -- it is what both ends of another protocol call it
        request = request.header(CONTENT_TYPE, "application/json");
        if let Some(key) = &self.key {
            request = request.header(AUTHORIZATION, format!("Bearer {key}"));
        }
        let mut response =
            request.send(asked).map_err(|error| Failure::Later(error.into(), None))?;
        let status = response.status();
        let after = response.headers().get(RETRY_AFTER);
        let after = after.and_then(|after| after.to_str().ok()?.parse().ok());
        let body = response.body_mut().with_config().limit(LIMIT).read_to_vec();
        let body = body.map_err(|error| Failure::Later(error.into(), None))?;
        if status.is_success() {
            return Answer::read(&body).map_err(Failure::Never);
        }
        let error = anyhow!("{status}: {}", String::from_utf8_lossy(&body).trim());
        let later = status.is_server_error() || status == StatusCode::TOO_MANY_REQUESTS;
        Err(if later { Failure::Later(error, after) } else { Failure::Never(error) })
    }
}
