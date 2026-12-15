language "../../../../languages/rust.toml"
language "../../../../languages/typescript.toml"
rule "unique" "../../../../../target/wasm32-wasip2/release/unique.wasm"

unique "struct|enum|class"
