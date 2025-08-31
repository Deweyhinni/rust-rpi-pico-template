{
  description = "Nix develop flake for this project";

  inputs = {
    nixpkgs.url      = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url  = "github:numtide/flake-utils";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = { self, nixpkgs, rust-overlay, flake-utils, ... }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        overlays = [ (import rust-overlay) ];
        pkgs = import nixpkgs {
          inherit system overlays;
        };

        rustTarget = "thumbv6m-none-eabi";

	rustToolchainNightly = pkgs.rust-bin.selectLatestNightlyWith (toolchain: toolchain.default);
	rustToolchainStable = pkgs.rust-bin.stable.latest.default.override {
          extensions = [ "rust-src" "rust-analyzer" ];
          targets = [ rustTarget ];
        };
      in
      {
        devShells.default = pkgs.mkShell rec {
          buildInputs = [
	    rustToolchainStable
            pkgs.pkg-config
	    pkgs.openssl
            
            pkgs.rust-bin.stable.latest.rust-analyzer

            pkgs.elf2uf2-rs
            pkgs.picotool
            pkgs.probe-rs
            pkgs.probe-rs-tools
            pkgs.gcc-arm-embedded

            pkgs.usbutils
            pkgs.udev
            pkgs.libusb1
          ];

          LD_LIBRARY_PATH = "${pkgs.lib.makeLibraryPath buildInputs}";

          RUST_TARGET = rustTarget;
          CC_thumbv6m_none_eabi = "arm-none-eabi-gcc";
          AR_thumbv6m_none_eabi = "arm-none-eabi-ar";
          CARGO_TARGET_THUMBV6M_NONE_EABI_LINKER = "arm-none-eabi-gcc";

          shellHook = ''
          '';
        };
      }
    );
}


