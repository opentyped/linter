language "../../../../languages/rust.toml"
rule "external" "../../../../../target/wasm32-wasip2/release/external.wasm"

layer "app" "src" "Cargo.toml" { external "serde" }
layer "net" "net" { external "ureq" }
