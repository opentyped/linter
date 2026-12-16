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
          # What others wrote is built once for a Cargo.lock, and only what is here for a commit.
          package = args:
            let
              all = {
                inherit version;
                src = self;
                strictDeps = true;
                doCheck = false;
                # Nothing of who built it is in what is built.
                preBuild = ''export RUSTFLAGS="--remap-path-prefix=$NIX_BUILD_TOP=/build"'';
              } // args;
            in
            rust.buildPackage (all // {
              cargoArtifacts = rust.buildDepsOnly (removeAttrs all [ "installPhaseCommand" "LINTER_CATALOG" ]);
            });
        in
        rec {
          default = linter;

          # It knows the rules and languages of its release. Not their SHA-256: the same code is other
          # bytes on another system, and the release has those of one.
          linter = package {
            pname = "linter";
            cargoExtraArgs = "--locked -p linter";
            nativeBuildInputs = [ pkgs.cmake ];
            dontUseCmakeConfigure = true;
            LINTER_CATALOG = pkgs.runCommand "catalog.json" { } ''
              ${pkgs.jq}/bin/jq 'del(.entries[].sha256)' ${release}/catalog.json > $out
            '';
            meta.mainProgram = "linter";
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
            url = "https://github.com/opentyped/linter/releases/download/v${version}";
          } ''
            mkdir $out && cp ${modules}/*.wasm $out && cd ${self}/domain
            sha() { sha256sum "$1" | cut -d' ' -f1; }
            # The file called $1 in an example.
            file() { awk -v of="-- $1 --" '/^-- .* --$/ { on = $0 == of; next } on' "$2"; }

            rule() {
              name=$(basename "$2")
              jq -n --arg name "$name" --arg subject "$1" \
                --arg about "$(sed -n '/^\/\/!/!q; s/^\/\/! \{0,1\}//p' "$2/lib.rs")" \
                --arg spec "$(file arch/arch.spec "$2/example.txt" | sed '/^\(language\|rule\) /d' | sed '/./,$!d')" \
                --arg findings "$(file findings "$2/example.txt")" \
                --arg url "$url/$name.wasm" --arg sha256 "$(sha $out/$name.wasm)" \
                '{ $name, $subject, $about, example: { $spec, $findings }, $url, $sha256 }'
            }

            # Its pack is no longer a file beside it, but one of the release.
            language() {
              name=$(basename "$1" .toml)
              pack=$(sed -n 's/^module = ".*\/release\/\(.*\)"$/\1/p' "$1")
              if [ -n "$pack" ]; then
                sed "s|^module = \".*/release/$pack\"$|module = \"$url/$pack\"\nsha256 = \"$(sha $out/$pack)\"|" "$1"
              else
                cat "$1"
              fi > $out/$name.toml
              jq -n --arg name "$name" --rawfile definition $out/$name.toml \
                --arg url "$url/$name.toml" --arg sha256 "$(sha $out/$name.toml)" \
                '{ $name, subject: "language", $definition, $url, $sha256 }'
            }

            model() {
              name=$(basename "$1" .toml)
              cp "$1" $out/$name.toml
              jq -n --arg name "$name" --rawfile definition "$1" \
                --arg url "$url/$name.toml" --arg sha256 "$(sha "$1")" \
                '{ $name, subject: "model", $definition, $url, $sha256 }'
            }

            # With every skill: it knows by name which are its own.
            architect() {
              name=$(basename "$1" .yaml)
              cp "$1" $out/$name.yaml
              jq -n --arg name "$name" --rawfile definition "$1" --slurpfile skills $skills \
                --arg about "$(sed -n 's/^about: //p' "$1")" \
                --arg url "$url/$name.yaml" --arg sha256 "$(sha "$1")" \
                '{ $name, subject: "architect", $about, $definition, skills: $skills[0], $url, $sha256 }'
            }
            skills=$(mktemp)
            for it in architects/skills/*.md; do
              jq -n --arg name "$(basename $it .md)" --rawfile text $it '{ ($name): $text }'
            done | jq -s add > $skills

            {
              for it in linting/rules/arch/*; do rule architecture $it; done
              for it in linting/rules/code/*; do rule code $it; done
              for it in linting/rules/repo/*; do rule files $it; done
              for it in linting/rules/language/*/*; do rule tool $it; done
              for it in parsing/languages/*.toml; do language $it; done
              for it in indexing/models/*.toml; do model $it; done
              for it in architects/agents/*.yaml; do architect $it; done
            } | jq -s '{ version: "v${version}", entries: . }' > $out/catalog.json
          '';
        });

      devShells = each (pkgs: {
        default = pkgs.mkShell {
          packages = [
            (toolchain pkgs)
            # tree-sitter's `wasm` feature builds wasmtime's C API with it.
            pkgs.cmake
            # The page of apps/view.
            pkgs.nodejs
          ];
        };
      });
    };
}
