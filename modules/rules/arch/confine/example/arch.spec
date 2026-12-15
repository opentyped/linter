language "../../../../languages/rust.toml"
language "../../../../languages/typescript.toml"
language "../../../../languages/python.toml"
language "../../../../languages/go.toml"
language "../../../../languages/php.toml"
language "../../../../languages/java.toml"
rule "confine" "../../../../../target/wasm32-wasip2/release/confine.wasm"

confine "std::process::Command" "child_process" "node:child_process" "subprocess" "os.system" "os/exec" "exec" "ProcessBuilder" "eval" {
    to "runtime/host" "unused"
}

layer "runtime" "runtime" {
    layer "host" "host"
    layer "kit" "kit"
}
layer "unused" "unused"
layer "app" "app"
