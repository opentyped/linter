use std::time::Duration;

use anyhow::Result;
use reqwest_middleware::ClientBuilder;
use reqwest_retry::{RetryTransientMiddleware, policies::ExponentialBackoff};
use rig_core::{
    DynModel,
    operation::Completion,
    providers::openai::{
        OpenAIConfig,
        wire::{DEEPSEEK, OPENAI, OPENROUTER},
    },
};
use rig_reqwest::{ReqwestMiddlewareClient, reqwest::Client};

/// How long one answer may take: those that think first take minutes.
const PATIENCE: Duration = Duration::from_mins(10);

/// How often it is asked again when it has no time, or is not reached.
const AGAIN: u32 = 4;

/// Who answers: a model at an endpoint that speaks as those of `OpenAI` do.
#[derive(Clone, Debug)]
pub struct Endpoint {
    /// The endpoint, up to `/chat/completions`.
    pub url: String,
    /// The key for it, where one is needed.
    pub key: Option<String>,
    /// The model, as the endpoint calls it.
    pub model: String,
}

impl Endpoint {
    /// The model, to be asked.
    pub(crate) fn model(&self) -> Result<DynModel<Completion>> {
        let url = self.url.trim_end_matches('/');
        // These two speak with an accent.
        let dialect = [&OPENROUTER, &DEEPSEEK].into_iter().find(|it| it.base_url == url);
        let mut config = OpenAIConfig::with_key(
            dialect.unwrap_or(&OPENAI),
            self.key.clone().unwrap_or_default(),
        );
        url.clone_into(&mut config.base_url);
        let again = ExponentialBackoff::builder().build_with_max_retries(AGAIN);
        let client = ClientBuilder::new(Client::builder().timeout(PATIENCE).build()?);
        let client = client.with(RetryTransientMiddleware::new_with_policy(again)).build();
        Ok(config.connect(ReqwestMiddlewareClient::from(client)).chat(&self.model).into())
    }
}
