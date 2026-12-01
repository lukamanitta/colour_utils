{
  description = "colour_utils — parse, convert, and manipulate colours";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      rust-overlay,
      ...
    }:
    let
      lib = nixpkgs.lib;
      systems = [
        "x86_64-linux"
        "aarch64-linux"
        "x86_64-darwin"
        "aarch64-darwin"
      ];

      eachSystem =
        f:
        lib.genAttrs systems (
          system:
          f (
            import nixpkgs {
              inherit system;
              overlays = [ (import rust-overlay) ];
            }
          )
        );

      version = "0.1.0";
    in
    {
      packages = eachSystem (
        pkgs:
        let
          rustToolchain = pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml;
          rustPlatform = pkgs.makeRustPlatform {
            cargo = rustToolchain;
            rustc = rustToolchain;
          };

          colour_utils = rustPlatform.buildRustPackage {
            pname = "colour_utils";
            inherit version;
            src = ./.;
            cargoLock.lockFile = ./Cargo.lock;
            nativeBuildInputs = [ rustToolchain ];

            # This is a library crate, so there is nothing to install.
            dontCargoInstall = true;
            installPhase = "mkdir -p $out";

            meta = {
              description = "Parse, convert, and manipulate colours in RGB, RGBA, HSV, and hexadecimal formats.";
              license = with lib.licenses; [
                mit
                asl20
              ];
            };
          };
        in
        {
          inherit colour_utils;
          default = colour_utils;
        }
      );

      devShells = eachSystem (
        pkgs:
        let
          rustToolchain = pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml;
        in
        {
          default = pkgs.mkShell {
            packages = [ rustToolchain ];
            inputsFrom = [ self.packages.${pkgs.stdenv.hostPlatform.system}.colour_utils ];
          };
        }
      );

      formatter = eachSystem (pkgs: pkgs.nixfmt);

      checks = eachSystem (
        pkgs:
        let
          inherit (self.packages.${pkgs.stdenv.hostPlatform.system}) colour_utils;

          # Reuse the build's vendored deps/toolchain but skip compilation and
          # just run the requested cargo command.
          mkCargoCheck =
            name: command:
            colour_utils.overrideAttrs (_: {
              pname = "colour_utils-check-${name}";
              dontCargoBuild = true;
              buildPhase = ":";
              doCheck = true;
              checkPhase = ''
                runHook preCheck
                ${command}
                runHook postCheck
              '';
              installPhase = "mkdir -p $out";
              dontFixup = true;
            });
        in
        {
          # buildRustPackage runs `cargo test` in its check phase.
          build = colour_utils;
          clippy = mkCargoCheck "clippy" "cargo clippy --offline --all-targets -- -D warnings";
          fmt = mkCargoCheck "fmt" "cargo fmt --check";
        }
      );

      overlays.default = final: prev: {
        colour_utils = self.packages.${final.stdenv.hostPlatform.system}.default;
      };
    };
}
