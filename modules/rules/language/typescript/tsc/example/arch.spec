language "../../../../../languages/typescript.toml"
ignore "ui/node_modules/**" reason="stands in for what npm installs"
rule "tsc" "../../../../../../target/wasm32-wasip2/release/tsc.wasm" { run "node_modules/.bin/tsc" }

layer "page" "ui" { tsc }
