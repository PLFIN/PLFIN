{
  description = "PLFIN - A desktop accounting and invoicing application built with iced";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = { self, nixpkgs, flake-utils, rust-overlay }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        overlays = [ (import rust-overlay) ];
        pkgs = import nixpkgs { inherit system overlays; };

        rustToolchain = pkgs.rust-bin.stable.latest.default.override {
          extensions = [ "rust-src" "rust-analyzer" "clippy" "rustfmt" ];
          targets = [
            "x86_64-pc-windows-gnu"
            "x86_64-apple-darwin"
            "aarch64-apple-darwin"
          ];
        };

        rustPlatform = pkgs.makeRustPlatform {
          cargo = rustToolchain;
          rustc = rustToolchain;
        };

        version = (builtins.fromTOML (builtins.readFile ./Cargo.toml)).package.version;

        guiLibs = with pkgs; [
          libxkbcommon
          wayland
          libx11
          libxcb
          libxcursor
          libxi
          libxrandr
          fontconfig
          freetype
          vulkan-loader
          mesa
          libGL
        ];

        libPath = pkgs.lib.makeLibraryPath guiLibs;

        src = pkgs.lib.cleanSourceWith {
          src = ./.;
          filter = path: type:
            !(type == "directory" && builtins.elem (baseNameOf path) [ "target" ]);
        };

        plfin = rustPlatform.buildRustPackage {
          pname = "plfin";
          inherit version;
          src = src;
          cargoLock.lockFile = ./Cargo.lock;
          nativeBuildInputs = [ pkgs.pkg-config pkgs.makeWrapper pkgs.librsvg pkgs.perl ];
          buildInputs = guiLibs;
          postInstall = ''
            mkdir -p $out/share/applications \
                     $out/share/icons/hicolor/scalable/apps \
                     $out/share/icons/hicolor/256x256/apps
            sed -e "s|__OUT__|$out|g" packaging/plfin.desktop \
              > $out/share/applications/com.plfin.PLFIN.desktop
            cp packaging/plfin.svg $out/share/icons/hicolor/scalable/apps/plfin.svg
            ${pkgs.librsvg}/bin/rsvg-convert -w 256 -h 256 \
              packaging/plfin.svg \
              -o $out/share/icons/hicolor/256x256/apps/plfin.png
            wrapProgram $out/bin/plfin \
              --prefix LD_LIBRARY_PATH : "${libPath}" \
              --set XKB_CONFIG_ROOT "${pkgs.xkeyboard-config}/share/X11/xkb"
          '';
        };
      in
      {
        packages.default = plfin;

        apps.default = {
          type = "app";
          program = "${plfin}/bin/plfin";
        };

        checks."windows-cross-check" = rustPlatform.buildRustPackage {
          pname = "plfin-windows-cross-check";
          inherit version;
          src = src;
          cargoLock.lockFile = ./Cargo.lock;
          doCheck = false;
          buildPhase = ''
            cargo check --target x86_64-pc-windows-gnu
          '';
          installPhase = ''
            mkdir -p $out
            echo "windows-cross-check OK" > $out/result
          '';
          nativeBuildInputs = [
            pkgs.pkg-config
            pkgs.perl
            pkgs.pkgsCross.mingwW64.buildPackages.gcc
            pkgs.pkgsCross.mingwW64.buildPackages.binutils
          ];
        };

        devShells.default = pkgs.mkShell {
          buildInputs = [
            rustToolchain
            pkgs.pkg-config
            pkgs.openssl
          ] ++ guiLibs;

          nativeBuildInputs = [
            pkgs.perl
            pkgs.pkgsCross.mingwW64.buildPackages.gcc
            pkgs.pkgsCross.mingwW64.buildPackages.binutils
            pkgs.zip
          ];

          RUST_SRC_PATH = "${rustToolchain}/lib/rustlib/src/rust/library";

          shellHook = ''
            export LD_LIBRARY_PATH="${libPath}"
            export WGPU_BACKEND="vulkan"
            echo "PLFIN GUI dev shell"
            echo "  rustc: $(rustc --version)"
            echo "  cargo: $(cargo --version)"
            echo ""
            echo "Commands:"
            echo "  cargo run     - Run the app"
            echo "  cargo build   - Build"
            echo "  cargo test    - Run tests"
            echo "  cargo clippy  - Lint"
            echo "  cargo fmt     - Format"
            echo "  cargo check --target x86_64-pc-windows-gnu  - Windows cross-check"
          '';
        };
      }
    );
}