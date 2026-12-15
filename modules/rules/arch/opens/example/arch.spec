language "../../../../languages/rust.toml"
language "../../../../languages/python.toml"
rule "opens" "../../../../../target/wasm32-wasip2/release/opens.wasm"

opens "std::fmt" "idle"
