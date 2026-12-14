language "../../../../languages/rust.toml"
rule "deny" "../../../../target/wasm32-wasip2/release/deny.wasm"

deny "diesel" "*::db::*"
