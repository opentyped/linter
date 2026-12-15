rule "clippy" "../../../../../../target/wasm32-wasip2/release/clippy.wasm" { run "cargo clippy" }

clippy "--offline"
