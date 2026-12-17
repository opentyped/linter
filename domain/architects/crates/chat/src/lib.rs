//! An endpoint that speaks as those of `OpenAI` do: `OpenRouter`, `DeepSeek`, or a model on this machine. It is
//! sent all that was said so far, and answers with what is said next.

mod answer;
mod endpoint;

pub use answer::{Answer, Call};
pub use endpoint::Endpoint;
