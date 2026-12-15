rule "prettier" "../../../../../../target/wasm32-wasip2/release/prettier.wasm" { run "node_modules/.bin/prettier" }

layer "page" "ui" { prettier "src" }
