language "../../../../languages/rust.toml"
rule "calls" "../../../../../target/wasm32-wasip2/release/calls.wasm"

calls "*.unwrap" "std::process::exit"
