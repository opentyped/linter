# A rule of your own

`short` reports each free function longer than `max` lines. In [lib.rs](lib.rs),
`check` reads the limit from `ctx.setting`, visits the sources selected by the
spec in `ctx.area` and asks `ctx.repository` for their declarations. Each
finding points to the first line of the function. `sdk::rule!(check)` exports
the callback and the opening documentation used by `stopslop describe`.

## Build

Run from the checkout root with the repository toolchain, the
`wasm32-wasip2` target and `stopslop` on PATH. The first command builds the
package reader used by the checkout's Rust language definition. The second
builds the rule in its own workspace against the local SDK.

```sh
cargo build --release --target wasm32-wasip2 -p pack-cargo
cargo build --release --target wasm32-wasip2 --manifest-path example/short/Cargo.toml \
    --target-dir example/short/target
```

## Try the rule

From the same directory, create a temporary repository for [fixture.rs](fixture.rs).
The first run may download the Rust grammar.

```sh
sample=$(mktemp -d)
git init -q "$sample"
mkdir "$sample/.stopslop" "$sample/src"
cp example/short/fixture.rs "$sample/src/lib.rs"
printf '[package]\nname = "sample"\nversion = "0.1.0"\n' > "$sample/Cargo.toml"
cat > "$sample/.stopslop/stopslop.spec" <<EOF_SPEC
language "$PWD/domain/parsing/languages/rust.toml"
rule "short" "$PWD/example/short/target/wasm32-wasip2/release/short.wasm"

short max=3
EOF_SPEC
stopslop -C "$sample" fmt
stopslop -C "$sample" lock
stopslop -C "$sample" describe short
stopslop -C "$sample" check
```

Expect exit status 1 and one finding at `src/lib.rs:5` for `total` saying
`function is too long`. The three-line `double` is exactly at the limit.

To exempt just `total`, put this comment directly above it in the sample's
`src/lib.rs` and run the check again. Expect one exception and no findings.

```rust
// stopslop:allow short -- keep the loop visible for the debugger
```

Remove the comment and change `max=3` to `max=7` in the temporary spec. Lock the change and
check again. Both functions should pass.

```sh
stopslop -C "$sample" lock
stopslop -C "$sample" check
```

## Adapting another rule

For an older four-argument callback, keep `sdk::rule!(check)` and take
`ctx: &Context`. To retain local names, use
`let Context { setting, area, repository, .. } = ctx;`.

A rule that runs tools needs explicit permission in the spec, for example
`rule "rustfmt" "rules/rustfmt.wasm" { run "cargo fmt" }`.
`ctx.programs.run` refuses a denied command. A completed command returns a
`Run` even on a nonzero exit. Check `run.failed()` and resolve reported
paths with `run.locate(path)`.
