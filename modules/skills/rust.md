# Rust

- A crate is the border the compiler holds too: a layer is a directory of crates, `"packages/*"`.
- `lib.rs` is the front door: what is in the crate, and no code. `main.rs` is an entrypoint.
- In a workspace `inherit` keeps versions in one place, and `unused` finds what no code needs.
- `pub` says that other crates use it; `pub(crate)` is for the rest.
- `carries` holds what a small crate brings with it through others.
