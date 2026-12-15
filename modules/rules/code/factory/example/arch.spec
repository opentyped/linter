language "../../../../languages/rust.toml"
language "../../../../languages/typescript.toml"
language "../../../../languages/python.toml"
language "../../../../languages/go.toml"
rule "factory" "../../../../../target/wasm32-wasip2/release/factory.wasm"

factory "struct|enum|class"
