{
  description = "2five — 2.5D collision/physics engine for Bevy";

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
    }:
    let
      systems = [
        "x86_64-linux"
        "aarch64-linux"
      ];

      forAllSystems =
        f:
        nixpkgs.lib.genAttrs systems (
          system:
          f (
            import nixpkgs {
              inherit system;
              overlays = [ (import rust-overlay) ];
            }
          )
        );

      rustToolchain =
        pkgs:
        pkgs.rust-bin.stable.latest.default.override {
          extensions = [
            "rust-src"
            "rust-analyzer"
            "clippy"
            "rustfmt"
          ];
        };

      # Runtime libraries required by Bevy/winit/wgpu on Linux.
      bevyLibs =
        pkgs: with pkgs; [
          alsa-lib
          udev
          libGL
          vulkan-loader
          wayland
          libxkbcommon
          libX11
          libxcursor
          libxi
          libxrandr
          fontconfig
          freetype
          pulseaudio
        ];
    in
    {
      devShells = forAllSystems (
        pkgs:
        let
          rust = rustToolchain pkgs;
        in
        {
          default = pkgs.mkShell {
            name = "2five";

            packages = with pkgs; [
              rust
              cargo-watch
              cargo-nextest
              just
              git
              pkg-config
              gcc
              vulkan-tools
              (writeShellScriptBin "clippy" ''
                exec ${rust}/bin/cargo-clippy "$@"
              '')
            ];

            buildInputs = bevyLibs pkgs;

            LD_LIBRARY_PATH =
              pkgs.lib.makeLibraryPath (bevyLibs pkgs) + ":/run/opengl-driver/lib";
            RUST_SRC_PATH = "${rust}/lib/rustlib/src/rust/library";
            RUST_BACKTRACE = "1";
            RUST_LOG = "info";

            shellHook = ''
              echo "2five — 2.5D physics/collision engine for Bevy dev shell"
              echo "  just check   # cargo check --workspace"
              echo "  just test    # cargo test --workspace"
              echo "  just run     # build and run the Bevy engine testbench"
              echo "  just fmt     # cargo fmt --all"
              echo "  just clippy  # cargo clippy --workspace --all-targets -- -D warnings"
            '';
          };
        }
      );

      formatter = forAllSystems (pkgs: pkgs.nixfmt);
    };
}
