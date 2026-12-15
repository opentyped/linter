rule "eslint" "../../../../../../target/wasm32-wasip2/release/eslint.wasm" { run "node_modules/.bin/eslint" }

layer "page" "ui" { eslint "src" }
