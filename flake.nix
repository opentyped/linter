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
                preBuild = remap;
              } // args;
            in
            rust.buildPackage (all // {
              cargoArtifacts = rust.buildDepsOnly (
                removeAttrs all [ "installPhaseCommand" "LINTER_CATALOG" "LINTER_LANGUAGES" ]
                // { preBuild = remap; }
              );
            });
        in
        rec {
          default = linter;

          # It knows the rules and languages of its release. Not their SHA-256: the same code is other
          # bytes on another system, and the release has those of one.
          linter = package {
            pname = "linter";
            cargoExtraArgs = "--locked -p linter -p search -p architect -p mcp";
            nativeBuildInputs = [ pkgs.cmake ];
            dontUseCmakeConfigure = true;
            LINTER_CATALOG = pkgs.runCommand "catalog.json" { } ''
              ${pkgs.jq}/bin/jq 'del(.entries[].sha256)' ${release}/catalog.json > $out
            '';
            # What a program reads code with that has no spec: the packs are these, and not a release's.
            LINTER_LANGUAGES = pkgs.runCommand "languages" { } ''
              mkdir $out && cp ${self}/domain/parsing/languages/*.toml $out
              sed -i 's|^module = ".*/release/|module = "${modules}/|' $out/*.toml
            '';
            preBuild = ''
              ${remap}
              cp -r ${page} apps/linter/ui/dist
            '';
            meta.mainProgram = "linter";
          };

          # What `linter ui` shows.
          page = pkgs.buildNpmPackage {
            pname = "page";
            inherit version;
            src = ./apps/linter/ui;
            npmDeps = pkgs.importNpmLock { npmRoot = ./apps/linter/ui; };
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

            {
              for it in linting/rules/arch/*; do rule architecture $it; done
              for it in linting/rules/code/*; do rule code $it; done
              for it in linting/rules/repo/*; do rule files $it; done
              for it in linting/rules/language/*/*; do rule tool $it; done
              for it in parsing/languages/*.toml; do language $it; done
            } | jq -s '{ version: "v${version}", entries: . }' > $out/catalog.json
          '';
        });

      devShells = each (pkgs: {
        default = pkgs.mkShell {
          packages = [
            (toolchain pkgs)
            # tree-sitter's `wasm` feature builds wasmtime's C API with it.
            pkgs.cmake
            # The page of apps/linter.
            pkgs.nodejs
          ];
        };
      });
    };
}
