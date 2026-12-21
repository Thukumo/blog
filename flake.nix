{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
    rust-overlay.url = "github:oxalica/rust-overlay";
    crane.url = "github:ipetkov/crane/v0.24.0";
  };

  outputs =
    {
      self,
      nixpkgs,
      rust-overlay,
      crane,
    }:
    let
      system = "x86_64-linux";
      pkgs = import nixpkgs {
        inherit system;
        overlays = [ rust-overlay.overlays.default ];
      };

      rustToolchain = pkgs.rust-bin.stable.latest.default.override {
        targets = [
          "wasm32-unknown-unknown"
          "x86_64-unknown-linux-musl"
        ];
      };

      craneLib = (crane.mkLib pkgs).overrideToolchain rustToolchain;

      LEPTOS_OUTPUT_NAME = "blog";
      LEPTOS_SITE_ROOT = "/share/${LEPTOS_OUTPUT_NAME}/site";
      LEPTOS_SITE_PKG_DIR = "pkg";
      LEPTOS_SITE_ADDR = "127.0.0.1:3000";
      LEPTOS_ASSETS_DIR = "public";
      commonArgs = rec {
        src = pkgs.lib.fileset.toSource {
          root = ./.;
          fileset = pkgs.lib.fileset.difference (pkgs.lib.fileset.fromSource (pkgs.lib.cleanSource ./.)) ./${LEPTOS_ASSETS_DIR};
        };
        cargoVendorDir = craneLib.vendorCargoDeps { inherit src; };
        strictDeps = true;
        doCheck = false;
        env.LEPTOS_OUTPUT_NAME = LEPTOS_OUTPUT_NAME;
      };

      siteArgs = commonArgs // {
        cargoExtraArgs = "--locked --features hydrate";
        CARGO_BUILD_TARGET = "wasm32-unknown-unknown";
        CARGO_PROFILE = "wasm-release";
      };

      site = craneLib.cargoBuild (
        siteArgs
        // {
          cargoArtifacts = craneLib.buildDepsOnly siteArgs;
          doInstallCargoArtifacts = false;
          # Cargo.toml, flake.lockの更新の際、wasm-bindgen-cliのバージョンが合っているか確認すること
          nativeBuildInputs = with pkgs; [
            wasm-bindgen-cli
            binaryen
            # これ付けないとimageが無駄にデカくなる
            craneLib.removeReferencesToVendoredSourcesHook
          ];
          doCheck = false;
          installPhaseCommand = ''
            pkg=$out${LEPTOS_SITE_ROOT}/${LEPTOS_SITE_PKG_DIR}/
            mkdir -p $pkg
            wasm-bindgen --target web --out-name ${LEPTOS_OUTPUT_NAME} \
              --out-dir $pkg \
              target/wasm32-unknown-unknown/wasm-release/${LEPTOS_OUTPUT_NAME}.wasm
            wasm-opt -Oz --enable-bulk-memory --enable-nontrapping-float-to-int \
              $pkg/${LEPTOS_OUTPUT_NAME}_bg.wasm -o $pkg/${LEPTOS_OUTPUT_NAME}.wasm
            rm $pkg/${LEPTOS_OUTPUT_NAME}_bg.wasm
          '';
        }
      );

      siteAssets = pkgs.runCommand "blog-site-assets" { } ''
        mkdir -p $out${LEPTOS_SITE_ROOT}
        cp -r ${./${LEPTOS_ASSETS_DIR}}/. $out${LEPTOS_SITE_ROOT}
      '';

      serverArgs = commonArgs // {
        cargoExtraArgs = "--locked --features ssr";
        CARGO_BUILD_TARGET = "x86_64-unknown-linux-musl";
        CARGO_BUILD_RUSTFLAGS = "-C target-feature=+crt-static";
      };

      server = craneLib.buildPackage (
        serverArgs
        // {
          cargoArtifacts = craneLib.buildDepsOnly serverArgs;
        }
      );
    in
    {
      packages.${system} = rec {
        image = pkgs.dockerTools.buildImage rec {
          name = "blog";
          copyToRoot = pkgs.buildEnv {
            name = "${name}-root";
            paths = [
              server
              site
              siteAssets
            ];
            pathsToLink = [
              "/bin"
              "/share"
            ];
          };
          config = {
            Cmd = [ "/bin/blog" ];
            Env = [
              "LEPTOS_OUTPUT_NAME=${LEPTOS_OUTPUT_NAME}"
              "LEPTOS_SITE_ROOT=${LEPTOS_SITE_ROOT}"
              "LEPTOS_SITE_PKG_DIR=${LEPTOS_SITE_PKG_DIR}"
              "LEPTOS_SITE_ADDR=${LEPTOS_SITE_ADDR}"
            ];
          };
        };
        default = image;
      };

      devShells.${system}.default = pkgs.mkShell {
        packages = with pkgs; [
          rustToolchain
          cargo-leptos
          wasm-bindgen-cli # cargo-leptosが要求する
        ];
      };
      formatter.${system} = nixpkgs.legacyPackages.${system}.nixfmt-tree;
    };
}
