{
  inputs = {
    flake-utils.url = "github:numtide/flake-utils";
    naersk.url = "github:nix-community/naersk";
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
    fenix.url = "github:nix-community/fenix";
  };

  outputs = { self, flake-utils, naersk, nixpkgs, fenix, }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        pkgs = (import nixpkgs) {
          inherit system;
          overlays = [ fenix.overlays.default ];
        };

        naersk' = pkgs.callPackage naersk { };

        nativeBuildInputs = with pkgs; [ # build-time dependencies
          pkg-config
          vulkan-headers
          ### Rust ###
          alejandra
          rust-analyzer
          wgsl-analyzer
          (pkgs.fenix.stable.withComponents [
            "cargo"
            "clippy"
            "rust-src"
            "rustc"
            "rustfmt"
          ])
        ];
        buildInputs = with pkgs; [ # runtime dependencies
          ### Graphics ###
          libglvnd
          mesa
          libdrm
          udev
          openssl
          ### Vulkan ###
          vulkan-loader
          vulkan-validation-layers
          vulkan-extension-layer
          ### Wayland ###
          wayland
          wayland-protocols
          ### X11 ###
          libx11
          libxcursor
          libxi
          libxrandr
          libxinerama
          libxkbcommon
        ];
      in {
        defaultPackage = naersk'.buildPackage { src = ./.; };
        devShell = pkgs.mkShell {
          inherit buildInputs nativeBuildInputs;
          LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath (with pkgs; [
            libglvnd
            vulkan-loader
            wayland
            libxkbcommon
            libx11
            libxcursor
            libxi
            libxrandr
            libxinerama
          ]);
          # WINIT_UNIX_BACKEND = ""; # x11 | wayland
          RUST_LOG = "warn,wgsltoy=trace";
          RUST_BACKTRACE = "full";
        };
      });
}
