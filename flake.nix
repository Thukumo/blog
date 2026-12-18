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

      server = pkgs.pkgsStatic.rustPlatform.buildRustPackage {
        pname = "blog";
        version = "0.1.0";
        src = pkgs.lib.cleanSource ./.;
        cargoLock.lockFile = ./Cargo.lock;
      };
    in
    {
      packages.${system} = {
        default = pkgs.dockerTools.buildImage rec {
          name = "blog";
          copyToRoot = pkgs.buildEnv {
            name = "${name}-root";
            paths = [ server ];
            pathsToLink = [ "/bin" ];
          };
          config.Cmd = [ "/bin/blog" ];
          Env = [
            "LEPTOS_OUTOUT_NAME=blog"
            "LEPTOS_SITE_ROOT="
          ];
        };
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
