{
  description = "Advent Of Codes";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };

    crane.url = "github:ipetkov/crane";

    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs = {
    self,
    nixpkgs,
    flake-utils,
    crane,
    rust-overlay,
    ...
  }:
    flake-utils.lib.eachDefaultSystem (system: let
      pkgs = import nixpkgs {
        inherit system;
        overlays = [rust-overlay.overlays.default];
      };
      myBuildInputs = with pkgs; [pkg-config openssl rustPlatform.bindgenHook cmake z3 mpfr m4];
      toolchain = pkgs.rust-bin.stable.latest.default;
      mkPackage = name: let
        craneLib = (crane.mkLib pkgs).overrideToolchain toolchain;
      in (craneLib.buildPackage {
        src = let
          htmlFilter = path: builtins.match ".*html$" path != null;
          files = path: type:
            (htmlFilter path) || (craneLib.filterCargoSources path type);
        in
          pkgs.lib.cleanSourceWith {
            src = craneLib.path ./${name}/.;
            filter = files;
          };
        buildInputs = myBuildInputs;
      });
    in {
      packages =
        builtins.listToAttrs (map (name: {
            inherit name;
            value = mkPackage name;
          }) [
            "aoc2015"
            "aoc2016"
            "aoc2017"
            "aoc2018"
            "aoc2019"
            "aoc2020"
            "aoc2021"
            "aoc2022"
            "aoc2023"
            "aoc2024"
            "aoc2025"
            "aoc2026"
          ])
        // {
          default = mkPackage "xaoc";
        };
      devShells.default = pkgs.mkShell {
        buildInputs =
          [
            self.packages.${system}.default
            (toolchain.override {extensions = ["rust-src" "rust-analyzer"];})
            pkgs.cargo-watch
          ]
          ++ myBuildInputs;
      };
    });
}
