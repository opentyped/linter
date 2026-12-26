use anyhow::{Result, bail, ensure};
use serde_json::{Value, json};
use tiny_http::Method;
use toolbox::Toolbox;

pub(super) fn answer(tools: &Toolbox, method: &Method, name: &str, body: Value) -> Result<Value> {
    match method {
        Method::Get if name.is_empty() => Ok(serde_json::to_value(tools.tools())?),
        Method::Post if !name.is_empty() => {
            ensure!(tools.tools().iter().any(|t| t.name == name), "tool unavailable");
            let result = tools.call(name, serde_json::from_value(body)?)?;
            Ok(json!({"result":result}))
        }
        _ => bail!("expected GET tools or POST tools/name"),
    }
}
