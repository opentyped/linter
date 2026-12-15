language "../../../../languages/rust.toml"
rule "owned" "../../../../../target/wasm32-wasip2/release/owned.wasm"

owned
layer "models" "models" {
    owned
    layer "wallet" "wallet"
}
