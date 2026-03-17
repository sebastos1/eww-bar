{
  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs/nixos-unstable";
    rust-overlay.url = "github:oxalica/rust-overlay";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs =
    {
      self,
      nixpkgs,
      rust-overlay,
      flake-utils,
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        pkgs = import nixpkgs {
          inherit system;
          overlays = [ rust-overlay.overlays.default ];
        };
        rust = pkgs.rust-bin.stable.latest.default;
      in
      {
        devShells.default = pkgs.mkShell {
          buildInputs = [ rust ];
          packages = with pkgs; [
            eww
            jq
          ];
        };

        # packages.default = pkgs.rustPlatform.buildRustPackage {
        #   pname = "niri-eww";
        #   version = "0.1.0";
        #   src = ./niri-eww;
        #   cargoLock.lockFile = ./Cargo.lock;
        # };
      }
    );
}
