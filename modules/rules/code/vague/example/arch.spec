language "../../../../languages/rust.toml"
rule "vague" "../../../../../target/wasm32-wasip2/release/vague.wasm"

vague "core" "util" "utils" "facts" "shared" "info" hint="name what it does"

layer "core" "core/in" { vague "core" }
