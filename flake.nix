{
  description = "Hivegame.com's flake to setup everything";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs =
    {
      self,
      nixpkgs,
      rust-overlay,
      flake-utils,
      ...
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        overlays = [ (import rust-overlay) ];
        pkgs = import nixpkgs {
          inherit system overlays;
        };
        rustToolchain = pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml;
        # The locked cargo-leptos dependencies need a newer compiler than pinned nixpkgs.
        rustPlatform = pkgs.makeRustPlatform {
          cargo = rustToolchain;
          rustc = rustToolchain;
        };
        cargo-leptos = (pkgs.cargo-leptos.override { inherit rustPlatform; }).overrideAttrs (finalAttrs: _: {
          version = pkgs.lib.removeSuffix "\n" (builtins.readFile ./.cargo/cargo-leptos-version);
          src = pkgs.fetchCrate {
            inherit (finalAttrs) pname version;
            hash = "sha256-Gi50Rm10JO0CZYp+fbSNqdS93PKU9/T8PC9A6dBhZu8=";
          };
          cargoDeps = rustPlatform.fetchCargoVendor {
            inherit (finalAttrs) pname version src;
            hash = "sha256-LDD7C1QrCDG63+HnyMYa7cpBszhdJkj+PoccgVkBZr8=";
          };
        });
        nokamute = pkgs.callPackage (pkgs.fetchFromGitHub {
          owner = "frisoft";
          repo = "nokamute";
          rev = "master";
          sha256 = "sha256-7Q2VuVexug0iqBXEzHfQ/c9q7TfjL56psGbq5sU2Nw4=";
        }) { };
        aliases = [
          (pkgs.writeShellScriptBin "server" ''
            #!/usr/bin/env bash
            cargo leptos watch
          '')
          (pkgs.writeShellScriptBin "migration" ''
            #!/usr/bin/env bash
            cd db;
            diesel migration "$@"
            cd ..
            echo "You are welcome! ┬─┬﻿ ノ( ゜-゜ノ) "
          '')
          (pkgs.writeShellScriptBin "fix" ''
            #!/usr/bin/env bash
            LEPTOS_OUTPUT_NAME="dev" cargo clippy --fix --all-features
            echo "You are welcome! ⊂(◉‿◉)つ"
          '')
          (pkgs.writeShellScriptBin "format" ''
            #!/usr/bin/env bash
            leptosfmt apis -q
            cargo fmt
            echo $(git diff --shortstat)
            echo "You are welcome! ٩( ๑╹ ꇴ╹)۶"
          '')
          (pkgs.writeShellScriptBin "pg-start" ''
            #!/usr/bin/env bash
            if [ -d ".pg" ]; then
              pg_ctl -D ".pg/data" -l ".pg/postgresql.log" -o "-k $PWD/.pg/run" start
            else
              initdb -D ".pg/data"
              mkdir ".pg/run"
              pg_ctl -D ".pg/data" -l ".pg/postgresql.log" -o "-k $PWD/.pg/run" start
            fi

            if ! psql -h localhost -d postgres -tAc "SELECT 1 FROM pg_roles WHERE rolname='hive-dev'" | grep -q 1; then
              createuser -h localhost --createdb hive-dev
            elif ! psql -h localhost -d postgres -tAc "SELECT rolcreatedb FROM pg_roles WHERE rolname='hive-dev'" | grep -q t; then
              psql -h localhost -d postgres -c 'ALTER ROLE "hive-dev" CREATEDB'
            fi

            for db in hive-local hive-test; do
              if ! psql -h localhost -d postgres -tAc "SELECT 1 FROM pg_database WHERE datname='$db'" | grep -q 1; then
                createdb -h localhost -O hive-dev "$db"
              fi
            done

            echo "PotgreSQL started (log: .pg/postgresql.log)"
          '')
          (pkgs.writeShellScriptBin "pg-stop" ''
            #!/usr/bin/env bash
            pg_ctl -D "$PWD/.pg/data" -l "$PWD/.pg/postgresql.log" -o "-k $PWD/.pg/run" stop
            echo "PotgreSQL stopped"
          '')
          (pkgs.writeShellScriptBin "database" ''
            #!/usr/bin/env bash
            psql postgres://hive-dev@localhost:/hive-local
          '')
          (pkgs.writeShellScriptBin "hive-hydra" ''
            #!/usr/bin/env bash
            cargo run --package hive-hydra -- --config hive-hydra/hive-hydra.yaml
          '')
          (pkgs.writeShellScriptBin "hydra" ''
            #!/usr/bin/env bash
            cargo run --package hive-hydra -- --config hive-hydra/hive-hydra.prod.yaml
          '')
        ];
        worktreeCommand =
          name:
          pkgs.writeShellApplication {
            name = "hive-${name}";
            runtimeInputs = with pkgs; [
              git
              postgresql_18
              caddy
              gum
              gh
              direnv
              curl
              lsof
              coreutils
              gnused
              gnugrep
            ];
            runtimeEnv.WT_LIB = "${./scripts/worktree}";
            runtimeEnv.HIVE_WORKTREE_RUNTIME = "nix";
            text = builtins.readFile (./scripts/worktree + "/${name}.sh");
          };
        worktreeCommands = map worktreeCommand [
          "setup"
          "run"
          "cleanup"
        ];
      in
      with pkgs;
      {
        devShells.default = mkShell rec {
          buildInputs =
            [
              (diesel-cli.override {
                sqliteSupport = false;
                mysqlSupport = false;
                postgresqlSupport = true;
              })
              pkg-config
              cacert
              cargo-make
              trunk
              dart-sass
              leptosfmt
              postgresql
              flyctl
              cargo-leptos
              binaryen
              llvmPackages.bintools
              tailwindcss_4
              openssl
              # Only for clients/python: the bot client and its one dependency.
              (python3.withPackages (ps: [ ps.websockets ]))
              # nokamute # The AI used by hive-hydra - temporarily disabled due to darwin SDK issue
              (rustToolchain.override (toolchain: {
                extensions = toolchain.extensions ++ [ "rust-src" "rust-analyzer" ];
              }))
            ]
            ++ aliases
            ++ worktreeCommands;
          shellHook = ''
            export CARGO_TARGET_DIR="$PWD/.cargo/target"
            export PATH="$PATH:''${CARGO_HOME:-$HOME/.cargo}/bin"
            # Install wasm-bindgen-cli at the version matching our Cargo.lock
            WASM_BINDGEN_VERSION="0.2.126"
            if ! command -v wasm-bindgen &> /dev/null || [[ "$(wasm-bindgen --version 2>/dev/null | cut -d' ' -f2)" != "$WASM_BINDGEN_VERSION" ]]; then
              echo "Installing wasm-bindgen-cli $WASM_BINDGEN_VERSION..."
              cargo install wasm-bindgen-cli --version "$WASM_BINDGEN_VERSION" --quiet
            fi
            echo "Welcome to hivegame.com"
            echo "'server' to start everything"
            echo "'hive-hydra' to start hive-hydra for playing with bots"
            echo "'hydra' to start hydra productively"
            echo "'format' to make the code look nice"
            echo "'pg-start' to start PosgreSQL"
            echo "'migration' to 'run', 'revert', ... DB changes"
            echo "'pg-stop' to stop PosgreSQL"
            echo "'database' to connect to the PosgreSQL database"
            echo "'hive-setup <branch>' for a worktree with its own database and URL"
            echo "'hive-run <name>' to serve a worktree, 'hive-cleanup' to remove worktrees"
          '';
          LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath buildInputs;
        };
      }
    );
}
