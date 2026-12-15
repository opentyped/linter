language "../../../../languages/rust.toml"
rule "files" "../../../../../target/wasm32-wasip2/release/files.wasm"

layer "rules" "rules/*" {
    files { require "mod.rs"; only "*.rs" }
}
