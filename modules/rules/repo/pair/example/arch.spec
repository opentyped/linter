rule "pair" "../../../../../target/wasm32-wasip2/release/pair.wasm"

pair "sql/*.up.sql" "sql/*.down.sql" hint="say how to undo it"
pair "sql/*.none" "*"
