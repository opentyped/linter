const KEY: &str = "key";

fn name() -> &'static str {
    "arch.spec"
}

#[serde(rename_all = "snake_case")]
struct SaidO;
