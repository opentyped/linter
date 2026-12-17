use std::sync::{
    Arc, Mutex, PoisonError,
    atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering},
};

use rig_agent::{
    AgentHook, HookContext,
    agent::{
        CompletionCallAction, CompletionCallEvent, InvalidToolCallAction, InvalidToolCallContext,
        ModelTurnAction, ModelTurnFinished,
    },
    completion::FinishReason,
};
use rig_core::{
    effect::{EffectId, EffectKind, HandlerDescriptor, HandlerKey, Outcome},
    error::ErrorReport,
    message::{self, AssistantContent},
    serve::{self, Recorder},
    streaming::{Item, StreamEvent},
    tool::ToolResultContext,
};

/// How often one that says that it is done, and is not, is told so.
const REMINDED: u32 = 3;

/// Who is told what goes on.
pub(crate) type Told = Arc<dyn Fn(&str) + Send + Sync>;

/// Says what is missing for work to be done; or why nobody can say.
pub(crate) type Missing = Arc<dyn Fn() -> Result<Vec<String>, String> + Send + Sync>;

/// Who looks after an agent: what it calls and takes, and whether it is done when it says so.
pub(crate) struct Watch {
    /// What the work is called.
    pub(crate) title: String,
    /// How many tokens it may take.
    pub(crate) most: u64,
    pub(crate) told: Told,
    pub(crate) missing: Missing,
    pub(crate) turns: AtomicU32,
    pub(crate) tokens: AtomicU64,
    /// What it cost in dollars, as far as the endpoint says so.
    pub(crate) cost: Mutex<Option<f64>>,
    /// Whether the endpoint does not say how many tokens an answer took.
    pub(crate) unsaid: AtomicBool,
    pub(crate) reminded: AtomicU32,
}

impl Watch {
    /// What is done about one that says that it is done.
    fn judge(&self) -> ModelTurnAction {
        match (self.missing)() {
            Err(error) => ModelTurnAction::Stop(error),
            Ok(missing) if missing.is_empty() => ModelTurnAction::Continue,
            Ok(_) if self.reminded.fetch_add(1, Ordering::Relaxed) >= REMINDED => {
                ModelTurnAction::Stop("it says that it is done, and is not".to_owned())
            }
            Ok(missing) => ModelTurnAction::retry_with_feedback(format!(
                "It is not done. The linter says:\n\n- {}",
                missing.join("\n- ")
            )),
        }
    }
}

/// What an agent is watched by.
pub(crate) struct Held(pub(crate) Arc<Watch>);

impl AgentHook for Held {
    /// One that calls what it does not have is told so, and goes on.
    // linter:allow each -- `rig` calls it so
    async fn on_invalid_tool_call(
        &self,
        _: &HookContext,
        call: &InvalidToolCallContext,
    ) -> Option<InvalidToolCallAction> {
        // What it is given and cannot be read is answered well by itself.
        let unknown = !call.available_tools.contains(&call.tool_name);
        let reason = format!("`{}` is no tool of yours", call.tool_name);
        unknown.then_some(InvalidToolCallAction::Skip { reason })
    }

    /// What it took so far is looked at before it is asked again.
    async fn on_completion_call(
        &self,
        _: &HookContext,
        _: CompletionCallEvent<'_>,
    ) -> CompletionCallAction {
        let Self(watch) = self;
        if watch.most == 0 {
            return CompletionCallAction::Continue;
        }
        if watch.unsaid.load(Ordering::Relaxed) {
            let why = "the endpoint does not say how many tokens it takes: `--tokens 0` goes on all the same";
            return CompletionCallAction::Stop(why.to_owned());
        }
        if watch.tokens.load(Ordering::Relaxed) < watch.most {
            return CompletionCallAction::Continue;
        }
        CompletionCallAction::Stop(format!("it was not done with {} tokens", watch.most))
    }

    // linter:allow each -- `rig` calls it so
    async fn on_model_turn_finished(
        &self,
        _: &HookContext,
        event: ModelTurnFinished<'_>,
    ) -> ModelTurnAction {
        if event.content.iter().any(|part| matches!(part, AssistantContent::ToolCall(_))) {
            return ModelTurnAction::Continue;
        }
        if event.finish_reason == Some(&FinishReason::Length) {
            return ModelTurnAction::Stop("the answer was cut: there is no room".to_owned());
        }
        self.0.judge()
    }
}

impl Recorder for Held {
    /// Every answer counts, whatever comes of it: it is paid for.
    fn resolve(&self, _: EffectId, outcome: Result<Outcome, ErrorReport>) {
        let Ok(Outcome::Completion(answer)) = outcome else { return };
        let Self(watch) = self;
        watch.turns.fetch_add(1, Ordering::Relaxed);
        match answer.usage.total_tokens {
            Some(tokens) => drop(watch.tokens.fetch_add(tokens, Ordering::Relaxed)),
            None => watch.unsaid.store(true, Ordering::Relaxed),
        }
        if let Some(cost) = &answer.usage.cost {
            let mut all = watch.cost.lock().unwrap_or_else(PoisonError::into_inner);
            *all = Some(all.unwrap_or_default() + cost.total);
        }
        let calls = answer.choice.iter().filter_map(|part| match part {
            AssistantContent::ToolCall(call) => Some(call.function.name.to_string()),
            _ => None,
        });
        let calls: Vec<String> = calls.collect();
        if !calls.is_empty() {
            (watch.told)(&format!("{}: {}", watch.title, calls.join(", ")));
        }
    }

    fn keep_events(&self) -> bool {
        false
    }

    fn handlers(&self, _: Vec<HandlerDescriptor>) {}
    fn begin(&self, _: EffectId, _: HandlerKey, _: EffectKind, _: serve::Origin) {}
    fn discard(&self, _: EffectId) {}
    fn patch(&self, _: EffectId, _: EffectKind) {}
    fn event(&self, _: EffectId, _: &Item<StreamEvent>) {}
    fn origin(&self, _: EffectId, _: &message::Origin) {}
    fn tool_output(&self, _: EffectId, _: ToolResultContext) {}
}
