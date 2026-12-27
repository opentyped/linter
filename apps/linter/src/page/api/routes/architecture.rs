use super::super::{
    error::Error,
    reply::{Reply, json},
    state::{AppState, Resources},
};
use crate::project::SEED;
use arch::{Accepted, Arch};
use axum::{extract::State, routing::get};
use serde::Serialize;
use std::sync::Arc;
use utoipa::ToSchema;
use utoipa_axum::routes;

pub(super) fn routes() -> Resources {
    Resources::new().routes(routes!(read)).route("/api/architecture/", get(read))
}

#[derive(Serialize, ToSchema)]
struct AcceptedProblem {
    rule: String,
    path: String,
    message: String,
}

#[derive(Serialize, ToSchema)]
#[serde(tag = "action", rename_all = "snake_case")]
enum Setup {
    Terminal { commands: Vec<&'static str>, overwrite: bool },
    Start,
    Resume { run: i64 },
}

impl From<workflow::Setup> for Setup {
    fn from(step: workflow::Setup) -> Self {
        match step {
            workflow::Setup::Init => {
                Self::Terminal { commands: vec!["linter init", SEED], overwrite: false }
            }
            workflow::Setup::Seed => Self::Terminal { commands: vec![SEED], overwrite: false },
            workflow::Setup::Restore => Self::Terminal { commands: vec![SEED], overwrite: true },
            workflow::Setup::Start => Self::Start,
            workflow::Setup::Resume { run } => Self::Resume { run },
        }
    }
}

#[derive(Serialize, ToSchema)]
#[schema(as = Architecture)]
#[serde(rename_all = "camelCase")]
struct ReadResponse {
    project: String,
    locked: bool,
    accepted: Vec<AcceptedProblem>,
    spec: String,
    spec_tree: Vec<spec::Statement>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    spec_error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    setup: Option<Setup>,
}

#[utoipa::path(
    get, path = "/api/architecture",
    operation_id = "getArchitecture",
    responses((status = 200, body = ReadResponse), Error)
)]
async fn read(State(state): State<Arc<AppState>>) -> Reply<ReadResponse> {
    json(state, |state| {
        let arch = Arch::find(&state.directory, &state.cache)?;
        let mut result = ReadResponse::structure(arch.as_ref().map_or("", Arch::text));
        result.project =
            state.directory.file_name().unwrap_or_default().to_string_lossy().into_owned();
        if let Some(arch) = arch {
            let accepted = arch.read::<Accepted>()?.unwrap_or_default();
            result.locked = arch.locked()?.is_ok();
            result.accepted = accepted
                .problems()
                .iter()
                .map(|p| AcceptedProblem {
                    rule: p.rule.clone(),
                    path: p.path.clone(),
                    message: p.message.clone(),
                })
                .collect();
        } else {
            result.setup = Some(workflow::next_setup(&state.directory)?.into());
        }
        Ok(result)
    })
    .await
}

impl ReadResponse {
    fn structure(text: &str) -> Self {
        let (spec_tree, spec_error) = match spec::syntax(text) {
            Ok(tree) => (tree, None),
            Err(error) => (Vec::new(), Some(error.to_string())),
        };
        Self {
            project: String::new(),
            locked: false,
            accepted: Vec::new(),
            spec: text.to_owned(),
            spec_tree,
            spec_error,
            setup: None,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::ReadResponse;
    use serde_json::json;

    #[test]
    fn nested_settings_keep_their_source_lines() {
        let text = r#"// one layer
layer "core" "src" {
    tree { file "*.rs" required=#true words=2 }
    /- deny "old"
    uses
}
"#;
        let data = json!(ReadResponse::structure(text));
        let layer = &data["specTree"][0];
        assert_eq!(layer["args"], json!(["core", "src"]));
        assert_eq!(layer["line"], 2);
        let children = &layer["children"];
        assert_eq!(children[1]["name"], "uses");
        let file = &children[0]["children"][0];
        assert_eq!(file["line"], 3);
        assert_eq!(file["props"], json!({"required":"true","words":"2"}));
    }

    #[test]
    fn syntax_failure_keeps_the_original_source() {
        let text = "layer {";
        let data = json!(ReadResponse::structure(text));
        assert_eq!(data["spec"], text);
        assert_eq!(data["specTree"], json!([]));
        assert!(data["specError"].as_str().is_some_and(|s| s.contains("arch.spec:")));
    }
}
