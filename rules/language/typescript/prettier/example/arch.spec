rule "prettier" "../../../../../target/wasm32-wasip2/release/prettier.wasm" { run "npx" }

layer "page" "ui" { prettier "src" }
