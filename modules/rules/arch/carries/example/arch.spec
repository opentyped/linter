language "../../../../languages/rust.toml"
rule "carries" "../../../../../target/wasm32-wasip2/release/carries.wasm"

layer "a" "a" { carries "serde" "idle" }
layer "rest" "b" "c"
