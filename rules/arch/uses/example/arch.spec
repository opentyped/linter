language "../../../../languages/rust.toml"
rule "uses" "../../../../target/wasm32-wasip2/release/uses.wasm"

layer "packages" "packages/*" { uses }
layer "apps" "apps/*" {
    uses "packages"
    layer "models" "src/models" { uses }
    layer "api" "src/api" { uses "models" }
}
