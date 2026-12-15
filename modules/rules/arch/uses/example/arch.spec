language "../../../../languages/rust.toml"
rule "uses" "../../../../../target/wasm32-wasip2/release/uses.wasm"

layer "packages" "packages/*" { uses }
layer "runtime" "runtime" {
    uses
    layer "kit" "kit" { uses }
    layer "host" "host" { uses "kit" }
}
layer "rules" "rules/*" { uses "runtime/kit" }
layer "apps" "apps/*" {
    uses "packages"
    layer "models" "src/models" { uses }
    layer "api" "src/api" { uses "models" }
}
layer "low" "low" { uses }
layer "mid" "mid" { uses "low" }
layer "high" "high/*" { uses "mid" }
