{
  pkgs,
  plfin,
}:

let
  libPath = pkgs.lib.makeLibraryPath plfin.guiLibs;
in
pkgs.mkShell {
  inputsFrom = [ plfin ];

  packages = with pkgs; [
    cargo
    clippy
    rust-analyzer
    rustc
    rustfmt
    zip
  ];

  RUST_SRC_PATH = "${pkgs.rustPlatform.rustLibSrc}";

  shellHook = ''
    export LD_LIBRARY_PATH="${libPath}''${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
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
  '';
}
