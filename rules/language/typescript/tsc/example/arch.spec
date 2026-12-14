rule "tsc" "../../../../../target/wasm32-wasip2/release/tsc.wasm" { run "npx" }

layer "page" "ui" { tsc }
