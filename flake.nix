{
  description = "Holds any codebase to a written architecture";

  inputs = {
    crane.url = "github:ipetkov/crane";
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = { self, nixpkgs, rust-overlay, crane, ... }:
    let
      systems = [ "aarch64-darwin" "x86_64-darwin" "aarch64-linux" "x86_64-linux" ];
      each = f: nixpkgs.lib.genAttrs systems (system:
        f (import nixpkgs { inherit system; overlays = [ rust-overlay.overlays.default ]; }));
      version = (nixpkgs.lib.importTOML ./Cargo.toml).workspace.package.version;
      toolchain = pkgs: pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml;
    in
    {
      packages = each (pkgs:
        let
          rust = (crane.mkLib pkgs).overrideToolchain toolchain;
          # Nothing of who built it is in what is built.
          remap = ''export RUSTFLAGS="--remap-path-prefix=$NIX_BUILD_TOP=/build"'';
          # What others wrote is built once for a Cargo.lock, and only what is here for a commit.
          package = args:
            let
              all = {
                inherit version;
                src = self;
                strictDeps = true;
                doCheck = false;
                # Keep Crane's dependency cache and final builds on the same target layout.
                CARGO_BUILD_BUILD_DIR = "target";
                preBuild = remap;
              } // args;
            in
            rust.buildPackage (all // {
              cargoArtifacts = rust.buildDepsOnly (
                removeAttrs all [ "installPhaseCommand" "STOPSLOP_CATALOG" "STOPSLOP_LANGUAGES" ]
                // { preBuild = remap; }
              );
            });
        in
        rec {
          default = stopslop;

          # It knows the rules and languages of its release. Not their SHA-256: the same code is other
          # bytes on another system, and the release has those of one.
          stopslop = package {
            pname = "stopslop";
            cargoExtraArgs = "--locked -p stopslop -p mcp";
            nativeBuildInputs = [ pkgs.cmake ];
            dontUseCmakeConfigure = true;
            STOPSLOP_CATALOG = pkgs.runCommand "catalog.json" { } ''
              ${pkgs.jq}/bin/jq 'del(.entries[].sha256)' ${release}/catalog.json > $out
            '';
            # What a program reads code with that has no spec: the packs are these, and not a release's.
            STOPSLOP_LANGUAGES = pkgs.runCommand "languages" { } ''
              mkdir $out && cp ${self}/domain/parsing/languages/*.toml $out
              sed -i 's|^module = ".*/release/|module = "${modules}/|' $out/*.toml
            '';
            preBuild = ''
              ${remap}
              cp -r ${ui} apps/stopslop/ui/dist
            '';
            meta.mainProgram = "stopslop";
          };

          # What `stopslop ui` shows.
          ui = pkgs.buildNpmPackage {
            pname = "ui";
            inherit version;
            src = ./apps/stopslop/ui;
            npmDeps = pkgs.importNpmLock { npmRoot = ./apps/stopslop/ui; };
            npmConfigHook = pkgs.importNpmLock.npmConfigHook;
            installPhase = "cp -r dist $out";
          };

          # Every rule and pack, as a WASM module.
          modules = package {
            pname = "modules";
            buildPhaseCargoCommand = "cargo modules --locked";
            installPhaseCommand = "mkdir $out && cp target/wasm32-wasip2/release/*.wasm $out";
            doNotPostBuildInstallCargoBinaries = true;
            dontFixup = true;
          };

          # What a release has beside the programs: the modules, the languages, and the catalog of
          # both, made of what each says of itself.
          release = pkgs.runCommand "release-${version}" {
            nativeBuildInputs = [ pkgs.jq ];
            url = "https://github.com/opentyped/stopslop/releases/download/v${version}";
          } ''
            set -eo pipefail
            mkdir "$out"
            cd ${self}/domain
            for dir in parsing/packs/*; do
              name=$(basename "$dir")
              cp "${modules}/$name.wasm" "$out/pack-$name.wasm"
            done
            sha() { sha256sum "$1" | cut -d' ' -f1; }
            # A named file can be empty, but its marker must be present.
            file() {
              awk -v marker="-- $1 --" '
                /^-- .* --$/ { on = $0 == marker; if (on) seen = 1; next }
                on { print }
                END { if (!seen) { print FILENAME ": missing " marker > "/dev/stderr"; exit 1 } }
              ' "$2"
            }

            rule() {
              name=$(basename "$2")
              cp "${modules}/$name.wasm" "$out/rule-$name.wasm"
              about=$(sed -n '/^\/\/!/!q; s/^\/\/! \{0,1\}//p' "$2/lib.rs")
              spec=$(file .stopslop/stopslop.spec "$2/example.txt" | sed '/^\(language\|rule\) /d' | sed '/./,$!d')
              findings=$(file findings "$2/example.txt")
              digest=$(sha "$out/rule-$name.wasm")
              jq -n --arg name "$name" --arg subject "$1" \
                --arg about "$about" --arg spec "$spec" --arg findings "$findings" \
                --arg url "$url/rule-$name.wasm" --arg sha256 "$digest" \
                '{ $name, $subject, $about, example: { $spec, $findings }, $url, $sha256 }'
            }

            # Its pack is no longer a file beside it, but one of the release.
            language() {
              name=$(basename "$1" .toml)
              pack=$(sed -n 's/^module = ".*\/release\/\(.*\)"$/\1/p' "$1")
              if [ -n "$pack" ]; then
                pack_digest=$(sha "$out/pack-$pack")
                sed "s|^module = \".*/release/$pack\"$|module = \"$url/pack-$pack\"\nsha256 = \"$pack_digest\"|" "$1"
              else
                cat "$1"
              fi > "$out/language-$name.toml"
              digest=$(sha "$out/language-$name.toml")
              jq -n --arg name "$name" --rawfile definition "$out/language-$name.toml" \
                --arg url "$url/language-$name.toml" --arg sha256 "$digest" \
                '{ $name, subject: "language", $definition, $url, $sha256 }'
            }

            {
              # A rule's directory is in the one of what it is about.
              for it in linting/rules/*/*; do
                subject=''${it%/*}
                rule "''${subject##*/}" "$it"
              done
              for it in parsing/languages/*.toml; do language "$it"; done
            } | jq -s '{ version: "v${version}", entries: . }' > $out/catalog.json
          '';
        });

      devShells = each (pkgs: {
        default = pkgs.mkShell {
          packages = [
            (toolchain pkgs)
            # tree-sitter's `wasm` feature builds wasmtime's C API with it.
            pkgs.cmake
            # The page of apps/stopslop.
            pkgs.nodejs
          ];
        };
      });
    };
}
