{
  inputs = {
    flake-utils.url = "github:numtide/flake-utils";
    naersk.url = "github:nix-community/naersk";
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
    fenix.url = "github:nix-community/fenix";
  };

  outputs =
    {
      self,
      flake-utils,
      naersk,
      nixpkgs,
      fenix,
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        pkgs = (import nixpkgs) {
          inherit system;
          overlays = [ fenix.overlays.default ];
        };

        rustToolchain = [
          (
            with pkgs.fenix;
            pkgs.fenix.combine [
              (with complete; [
                cargo
                clippy
                rust-src
                rustc
                rustfmt
                llvm-tools
              ])
              # Add build targets
              targets.wasm32-unknown-unknown.latest.rust-std
              targets.x86_64-pc-windows-msvc.latest.rust-std
            ]
          )
        ];

        naersk' = pkgs.callPackage naersk { };

        # Build-Time Dependencies:
        nativeBuildInputs =
          with pkgs;
          [
            ### Build ###
            pkg-config
            vulkan-headers
            clang
            cargo-xwin
            ### Tools ###
            alejandra
            rust-analyzer
            wgsl-analyzer
          ]
          ++ rustToolchain;

        # Runtime Dependencies:
        buildInputs = with pkgs; [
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
      in
      {
        defaultPackage = naersk'.buildPackage { src = ./.; };
        devShell = pkgs.mkShell {
          inherit buildInputs nativeBuildInputs;
          LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath (
            with pkgs;
            [
              libglvnd
              vulkan-loader
              wayland
              libxkbcommon
              libx11
              libxcursor
              libxi
              libxrandr
              libxinerama
            ]
          );
          # WINIT_UNIX_BACKEND = ""; # x11 | wayland
          RUST_LOG = "warn,wgsltoy=trace";
          RUST_BACKTRACE = "full";
        };
      }
    );
}
