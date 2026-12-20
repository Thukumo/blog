{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
    rust-overlay.url = "github:oxalica/rust-overlay";
  };

  outputs =
    {
      self,
      nixpkgs,
      rust-overlay,
    }:
    let
      system = "x86_64-linux";
      pkgs = import nixpkgs {
        inherit system;
        overlays = [ rust-overlay.overlays.default ];
      };

      rustToolchain = pkgs.rust-bin.stable.latest.default.override {
        targets = [ "wasm32-unknown-unknown" ];
      };
      LEPTOS_OUTPUT_NAME = "blog";
      LEPTOS_SITE_ROOT = "/share/${LEPTOS_OUTPUT_NAME}/site";
      LEPTOS_SITE_PKG_DIR = "pkg";
      LEPTOS_SITE_ADDR = "127.0.0.1:3000";
      LEPTOS_ASSETS_DIR = "public";

      site =
        (pkgs.makeRustPlatform {
          cargo = rustToolchain;
          rustc = rustToolchain;
        }).buildRustPackage
          {
            pname = "${LEPTOS_OUTPUT_NAME}-wasm";
            version = "0.1.0";
            src = pkgs.lib.cleanSource ./.;
            cargoLock.lockFile = ./Cargo.lock;
            env.LEPTOS_OUTPUT_NAME = LEPTOS_OUTPUT_NAME;
            # --targetが被るので
            buildPhase = ''
              runHook preBuild
              cargo build --offline --locked --lib --profile wasm-release \
                --no-default-features --features hydrate \
                --target wasm32-unknown-unknown
              runHook postBuild
            '';
            # Cargo.toml, flake.lockの更新の際、wasm-bindgen-cliのバージョンが合っているか確認すること
            nativeBuildInputs = with pkgs; [
              wasm-bindgen-cli
              binaryen
            ];
            doCheck = false;
            installPhase = ''
              pkg=$out${LEPTOS_SITE_ROOT}/${LEPTOS_SITE_PKG_DIR}/
              mkdir -p $pkg
              wasm-bindgen --target web --out-name ${LEPTOS_OUTPUT_NAME} \
                --out-dir $pkg \
                target/wasm32-unknown-unknown/wasm-release/${LEPTOS_OUTPUT_NAME}.wasm
              wasm-opt -Oz --enable-bulk-memory --enable-nontrapping-float-to-int \
                $pkg/${LEPTOS_OUTPUT_NAME}_bg.wasm -o $pkg/${LEPTOS_OUTPUT_NAME}.wasm
              rm $pkg/${LEPTOS_OUTPUT_NAME}_bg.wasm
              cp -r ${LEPTOS_ASSETS_DIR}/. $out${LEPTOS_SITE_ROOT}
            '';
          };
      server = pkgs.pkgsStatic.rustPlatform.buildRustPackage {
        pname = LEPTOS_OUTPUT_NAME;
        version = "0.1.0";
        src = pkgs.lib.cleanSource ./.;
        cargoLock.lockFile = ./Cargo.lock;
        env.LEPTOS_OUTPUT_NAME = LEPTOS_OUTPUT_NAME;
        cargoBuildFlags = [
          "--no-default-features"
          "--features"
          "ssr"
        ];
        doCheck = false;
      };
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
