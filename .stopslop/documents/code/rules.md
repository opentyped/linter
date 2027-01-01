---
template: process
directory: '.'
dependencies:
  files:
  - .stopslop/stopslop.spec
  - domain/linting/crates/sdk/src/contract.rs
  - domain/linting/rule.wit
  - domain/linting/rules/architecture/carries/Cargo.toml
  - domain/linting/rules/architecture/carries/lib.rs
  - domain/linting/rules/architecture/confine/Cargo.toml
  - domain/linting/rules/architecture/confine/lib.rs
  - domain/linting/rules/architecture/cycles/Cargo.toml
  - domain/linting/rules/architecture/cycles/lib.rs
  - domain/linting/rules/architecture/deny/Cargo.toml
  - domain/linting/rules/architecture/deny/lib.rs
  - domain/linting/rules/architecture/external/Cargo.toml
  - domain/linting/rules/architecture/external/lib.rs
  - domain/linting/rules/architecture/flow/Cargo.toml
  - domain/linting/rules/architecture/flow/lib.rs
  - domain/linting/rules/architecture/inherit/Cargo.toml
  - domain/linting/rules/architecture/inherit/lib.rs
  - domain/linting/rules/architecture/opens/Cargo.toml
  - domain/linting/rules/architecture/opens/lib.rs
  - domain/linting/rules/architecture/origins/Cargo.toml
  - domain/linting/rules/architecture/origins/lib.rs
  - domain/linting/rules/architecture/owned/Cargo.toml
  - domain/linting/rules/architecture/owned/lib.rs
  - domain/linting/rules/architecture/resolved/Cargo.toml
  - domain/linting/rules/architecture/resolved/lib.rs
  - domain/linting/rules/architecture/unused/Cargo.toml
  - domain/linting/rules/architecture/unused/lib.rs
  - domain/linting/rules/architecture/uses/Cargo.toml
  - domain/linting/rules/architecture/uses/lib.rs
  - domain/linting/rules/architecture/versions/Cargo.toml
  - domain/linting/rules/architecture/versions/lib.rs
  - domain/linting/rules/code/calls/Cargo.toml
  - domain/linting/rules/code/calls/lib.rs
  - domain/linting/rules/code/cohesive/Cargo.toml
  - domain/linting/rules/code/cohesive/lib.rs
  - domain/linting/rules/code/copies/Cargo.toml
  - domain/linting/rules/code/copies/lib.rs
  - domain/linting/rules/code/documented/Cargo.toml
  - domain/linting/rules/code/documented/lib.rs
  - domain/linting/rules/code/each/Cargo.toml
  - domain/linting/rules/code/each/lib.rs
  - domain/linting/rules/code/empty/Cargo.toml
  - domain/linting/rules/code/empty/lib.rs
  - domain/linting/rules/code/factory/Cargo.toml
  - domain/linting/rules/code/factory/lib.rs
  - domain/linting/rules/code/free/Cargo.toml
  - domain/linting/rules/code/free/lib.rs
  - domain/linting/rules/code/nesting/Cargo.toml
  - domain/linting/rules/code/nesting/lib.rs
  - domain/linting/rules/code/once/Cargo.toml
  - domain/linting/rules/code/once/lib.rs
  - domain/linting/rules/code/rest/Cargo.toml
  - domain/linting/rules/code/rest/lib.rs
  - domain/linting/rules/code/single/Cargo.toml
  - domain/linting/rules/code/single/lib.rs
  - domain/linting/rules/code/slim/Cargo.toml
  - domain/linting/rules/code/slim/lib.rs
  - domain/linting/rules/code/twins/Cargo.toml
  - domain/linting/rules/code/twins/lib.rs
  - domain/linting/rules/code/unique/Cargo.toml
  - domain/linting/rules/code/unique/lib.rs
  - domain/linting/rules/code/unsaid/Cargo.toml
  - domain/linting/rules/code/unsaid/lib.rs
  - domain/linting/rules/code/vague/Cargo.toml
  - domain/linting/rules/code/vague/lib.rs
  - domain/linting/rules/code/whole/Cargo.toml
  - domain/linting/rules/code/whole/lib.rs
  - domain/linting/rules/code/wrapper/Cargo.toml
  - domain/linting/rules/code/wrapper/lib.rs
  - domain/linting/rules/files/agree/Cargo.toml
  - domain/linting/rules/files/agree/lib.rs
  - domain/linting/rules/files/files/Cargo.toml
  - domain/linting/rules/files/files/lib.rs
  - domain/linting/rules/files/markdown/Cargo.toml
  - domain/linting/rules/files/markdown/lib.rs
  - domain/linting/rules/files/pair/Cargo.toml
  - domain/linting/rules/files/pair/lib.rs
  - domain/linting/rules/files/siblings/Cargo.toml
  - domain/linting/rules/files/siblings/lib.rs
  - domain/linting/rules/files/tree/Cargo.toml
  - domain/linting/rules/files/tree/lib.rs
  - domain/linting/rules/files/untracked/Cargo.toml
  - domain/linting/rules/files/untracked/lib.rs
  - domain/linting/rules/tool/clippy/Cargo.toml
  - domain/linting/rules/tool/clippy/lib.rs
  - domain/linting/rules/tool/eslint/Cargo.toml
  - domain/linting/rules/tool/eslint/lib.rs
  - domain/linting/rules/tool/prettier/Cargo.toml
  - domain/linting/rules/tool/prettier/lib.rs
  - domain/linting/rules/tool/rustfmt/Cargo.toml
  - domain/linting/rules/tool/rustfmt/lib.rs
  - domain/linting/rules/tool/tsc/Cargo.toml
  - domain/linting/rules/tool/tsc/lib.rs
reviewed:
  .stopslop/stopslop.spec: 70995cf826a53ec7
  domain/linting/crates/sdk/src/contract.rs: ffc0581f2ac6e8f1
  domain/linting/rule.wit: 269218b3923e6f7c
  domain/linting/rules/architecture/carries/Cargo.toml: 6031d5d9dd51f8f7
  domain/linting/rules/architecture/carries/lib.rs: ad97d68bc201067f
  domain/linting/rules/architecture/confine/Cargo.toml: a1f736081a5b579e
  domain/linting/rules/architecture/confine/lib.rs: 53893241f8577666
  domain/linting/rules/architecture/cycles/Cargo.toml: 27c2c5104faeb28a
  domain/linting/rules/architecture/cycles/lib.rs: 0746df8040a2c281
  domain/linting/rules/architecture/deny/Cargo.toml: 3a31220a54ff4c66
  domain/linting/rules/architecture/deny/lib.rs: cf8d7a006ebf883b
  domain/linting/rules/architecture/external/Cargo.toml: 58e6d4bb72687707
  domain/linting/rules/architecture/external/lib.rs: f306feda562fb336
  domain/linting/rules/architecture/flow/Cargo.toml: dde05530a73b43e2
  domain/linting/rules/architecture/flow/lib.rs: e3c968140d940cf1
  domain/linting/rules/architecture/inherit/Cargo.toml: d7b27061493f6784
  domain/linting/rules/architecture/inherit/lib.rs: 124daf3bb472e727
  domain/linting/rules/architecture/opens/Cargo.toml: a0b031199755263d
  domain/linting/rules/architecture/opens/lib.rs: 42c929d0f2daad6c
  domain/linting/rules/architecture/origins/Cargo.toml: e208f24e2bb51deb
  domain/linting/rules/architecture/origins/lib.rs: c38eb5cbbd990092
  domain/linting/rules/architecture/owned/Cargo.toml: 74fa564699c7990a
  domain/linting/rules/architecture/owned/lib.rs: 53b7ac6995ec3db7
  domain/linting/rules/architecture/resolved/Cargo.toml: 59e3f213231b5ec1
  domain/linting/rules/architecture/resolved/lib.rs: 56c59abeddaeceac
  domain/linting/rules/architecture/unused/Cargo.toml: fb0f3936543ae317
  domain/linting/rules/architecture/unused/lib.rs: 611d4dab3ddb325b
  domain/linting/rules/architecture/uses/Cargo.toml: e9c14fec4d940a3c
  domain/linting/rules/architecture/uses/lib.rs: b1fc6a1ad7a33538
  domain/linting/rules/architecture/versions/Cargo.toml: 513bd87cc3dc1b7c
  domain/linting/rules/architecture/versions/lib.rs: 6ae8e5bb4c4dd204
  domain/linting/rules/code/calls/Cargo.toml: c149fac581c8f20d
  domain/linting/rules/code/calls/lib.rs: 8c4c885fa31a5fee
  domain/linting/rules/code/cohesive/Cargo.toml: efca1f3a536474e8
  domain/linting/rules/code/cohesive/lib.rs: 0acfa4b98954d368
  domain/linting/rules/code/copies/Cargo.toml: 4466e8ca91f5a11d
  domain/linting/rules/code/copies/lib.rs: 068e970367fbc26e
  domain/linting/rules/code/documented/Cargo.toml: 711e32605c8f2030
  domain/linting/rules/code/documented/lib.rs: 230b44b21e0a40f5
  domain/linting/rules/code/each/Cargo.toml: 3baeb75ea5fd6f01
  domain/linting/rules/code/each/lib.rs: 000236b8cb96ba1a
  domain/linting/rules/code/empty/Cargo.toml: 4d17e6c6baf7dec7
  domain/linting/rules/code/empty/lib.rs: 2857d2ec6d297204
  domain/linting/rules/code/factory/Cargo.toml: 335fb7bcad3f9597
  domain/linting/rules/code/factory/lib.rs: 7a915a7b38b63f4b
  domain/linting/rules/code/free/Cargo.toml: 34cecf05504018ae
  domain/linting/rules/code/free/lib.rs: d88b5df220769b3e
  domain/linting/rules/code/nesting/Cargo.toml: 794b507d51a273b7
  domain/linting/rules/code/nesting/lib.rs: ec9e693435cebe19
  domain/linting/rules/code/once/Cargo.toml: d9c42a11ffb753fc
  domain/linting/rules/code/once/lib.rs: 5ba73b5333ebb9e6
  domain/linting/rules/code/rest/Cargo.toml: b9bf89c86d9e1d91
  domain/linting/rules/code/rest/lib.rs: 40891ade91eaa282
  domain/linting/rules/code/single/Cargo.toml: 40304294111b28d2
  domain/linting/rules/code/single/lib.rs: 0ace776da54b90c4
  domain/linting/rules/code/slim/Cargo.toml: 9e1ce732abb45b43
  domain/linting/rules/code/slim/lib.rs: d637b83534697540
  domain/linting/rules/code/twins/Cargo.toml: 7b3a1b91228fb7a0
  domain/linting/rules/code/twins/lib.rs: 08a22d70fadcad67
  domain/linting/rules/code/unique/Cargo.toml: 77712126a47862df
  domain/linting/rules/code/unique/lib.rs: 63cfedae36001ea9
  domain/linting/rules/code/unsaid/Cargo.toml: c00f5651da9030e8
  domain/linting/rules/code/unsaid/lib.rs: 20c763a65ff7836f
  domain/linting/rules/code/vague/Cargo.toml: 387efb4d4e570e85
  domain/linting/rules/code/vague/lib.rs: 1ee8cc1fe322b680
  domain/linting/rules/code/whole/Cargo.toml: 5ffa7a707b033a67
  domain/linting/rules/code/whole/lib.rs: beab35e08bebc921
  domain/linting/rules/code/wrapper/Cargo.toml: 83228af2b7459f0b
  domain/linting/rules/code/wrapper/lib.rs: 9521b67ced825d8f
  domain/linting/rules/files/agree/Cargo.toml: 26415778427aa118
  domain/linting/rules/files/agree/lib.rs: 9e4e098d4f3b36d9
  domain/linting/rules/files/files/Cargo.toml: ce1e2fa1f4376122
  domain/linting/rules/files/files/lib.rs: 86917486590eb725
  domain/linting/rules/files/markdown/Cargo.toml: 0c61f4b57ffabbb6
  domain/linting/rules/files/markdown/lib.rs: 859c28bd1b0a8775
  domain/linting/rules/files/pair/Cargo.toml: afffa034baf9424f
  domain/linting/rules/files/pair/lib.rs: 65300d0d08ce1918
  domain/linting/rules/files/siblings/Cargo.toml: ded6e683938f044d
  domain/linting/rules/files/siblings/lib.rs: 7e93e89acff9c3a8
  domain/linting/rules/files/tree/Cargo.toml: f94867c7a0e697f2
  domain/linting/rules/files/tree/lib.rs: 435f6c9fc7c07e87
  domain/linting/rules/files/untracked/Cargo.toml: 237b121d90d8fbb6
  domain/linting/rules/files/untracked/lib.rs: 021eb3650304d5e2
  domain/linting/rules/tool/clippy/Cargo.toml: 8c079a0cf48d286f
  domain/linting/rules/tool/clippy/lib.rs: e46e4a8be3664708
  domain/linting/rules/tool/eslint/Cargo.toml: 350c6bbab472b55e
  domain/linting/rules/tool/eslint/lib.rs: 2361bdd9abb4d9c8
  domain/linting/rules/tool/prettier/Cargo.toml: 63197a005eb22e40
  domain/linting/rules/tool/prettier/lib.rs: 749956842f2931c3
  domain/linting/rules/tool/rustfmt/Cargo.toml: 6bd4e325e9991dfb
  domain/linting/rules/tool/rustfmt/lib.rs: b3d8db817eb0d350
  domain/linting/rules/tool/tsc/Cargo.toml: 2d7c0bab5abf44d6
  domain/linting/rules/tool/tsc/lib.rs: 3e3604cc49332d41
---
# Which package checks a rule?

## Steps

A rule package builds a Wasm component. The host can ask it for documentation or check the supplied project facts. Some components can also attribute findings to specific targets.

The `sdk` crate defines the guest bindings for `domain/linting/rule.wit`. Each provider below depends on `sdk` to implement that contract.

### Rule components

| Package | Responsibility | Listed in project spec |
| --- | --- | --- |
| `rule-agree` | Compare facts that must agree across files. | Yes |
| `rule-calls` | Report calls forbidden by project policy. | Yes |
| `rule-carries` | Limit the dependency footprint a package brings in. | No |
| `rule-clippy` | Report diagnostics from Cargo Clippy. | Yes |
| `rule-cohesive` | Check whether members of a type belong together. | Yes |
| `rule-confine` | Keep specified uses inside designated layers. | Yes |
| `rule-copies` | Find repeated blocks of code. | Yes |
| `rule-cycles` | Show a shortest cycle through each participating file, layer instance or module. Follow re-exports to the original declaration when known. | Yes |
| `rule-deny` | Reject a prohibited name or reference. | Yes |
| `rule-documented` | Check file-level documentation. | Yes |
| `rule-each` | Check declaration names, sizes, parameters and members. | Yes |
| `rule-empty` | Report fieldless structs and other empty types. With `own=#true`, also flag types whose only field borrows a project type. | Yes |
| `rule-eslint` | Report ESLint diagnostics. | Yes |
| `rule-external` | Restrict third-party dependencies by layer. | No |
| `rule-factory` | Find functions that behave like constructors. | Yes |
| `rule-files` | Check required and permitted directory contents. | Yes |
| `rule-flow` | Check that more general code stays independent of more specific code. | Yes |
| `rule-free` | Find free functions that belong on their input type. | Yes |
| `rule-inherit` | Flag repeated workspace dependencies and shared declarations no package inherits. | Yes |
| `rule-markdown` | Check Markdown locations and size limits. | Yes |
| `rule-nesting` | Limit nested code depth. | Yes |
| `rule-once` | Locate literals repeated across files. | Yes |
| `rule-opens` | Detect imports that bring every name into scope. | Yes |
| `rule-origins` | Check where dependencies and replacements come from, including local paths. | Yes |
| `rule-owned` | Find source files left outside the layer definitions. | Yes |
| `rule-pair` | Check that each matching file has its counterpart. | No |
| `rule-prettier` | Report formatting differences from Prettier. | Yes |
| `rule-resolved` | Report imports whose targets could not be resolved. | Yes |
| `rule-rest` | Check Rust HTTP handler names and bodies against the route contract. | Yes |
| `rule-rustfmt` | Report formatting differences from rustfmt. | Yes |
| `rule-siblings` | Detect sibling names that suggest a shared directory. | Yes |
| `rule-single` | Identify private helpers with many inputs and a single direct caller. | Yes |
| `rule-slim` | Check the share of functions within size and complexity limits. | Yes |
| `rule-tree` | Check the structure and naming of nested directories. | Yes |
| `rule-tsc` | Report TypeScript compiler diagnostics. | Yes |
| `rule-twins` | Identify types with matching structure. | Yes |
| `rule-unique` | Find repeated names within a package. | Yes |
| `rule-unsaid` | Reject forbidden terms in code. | Yes |
| `rule-untracked` | Report untracked files over the configured limit. | Yes |
| `rule-unused` | Find unused direct dependencies. A package can name a dependency or one of its subpaths in a string literal outside tests. | Yes |
| `rule-uses` | Report a reference only when all possible targets cross the boundary and none is allowed. Group by the first target instance. | Yes |
| `rule-vague` | Flag names that conceal responsibility. | Yes |
| `rule-versions` | Compare exact version requirements for a registry package across manifests with the same filename. Even `1` and `^1` differ. | Yes |
| `rule-whole` | Keep a type and its implementation together. | Yes |
| `rule-wrapper` | Find private Rust free functions that forward each parameter exactly once. | Yes |

## Checks

Building a rule does not enable it. Check the project specification, locked module and enabled checks. A tool adapter also needs permission to invoke its program.

To check `copies`, try a repeated block followed by a third block that starts partway through the second. Expect one report for the second block and another for the later match. Its source may start inside a reported block.
