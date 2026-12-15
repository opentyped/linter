language "../../../../languages/rust.toml"
language "../../../../languages/python.toml"
language "../../../../languages/typescript.toml"
rule "unsaid" "../../../../../target/wasm32-wasip2/release/unsaid.wasm"

unsaid "npm" "go.mod" path="core/*" hint="a language's file says it"
