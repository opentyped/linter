language "../../../../languages/rust.toml"
rule "cycles" "../../../../../target/wasm32-wasip2/release/cycles.wasm"

cycles "files"
layer "parts" "src/*" { cycles "instances" }
