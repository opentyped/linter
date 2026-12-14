rule "eslint" "../../../../../target/wasm32-wasip2/release/eslint.wasm" { run "npx" }

layer "page" "ui" { eslint "src" }
