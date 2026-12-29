{
  lib,
  rustPlatform,
  pkg-config,
  makeWrapper,
  perl,
  libxkbcommon,
  wayland,
  fontconfig,
  freetype,
  vulkan-loader,
  mesa,
  libGL,
  xkeyboard-config,
}:

let
  version = (builtins.fromTOML (builtins.readFile ../Cargo.toml)).package.version;

  guiLibs = [
    libxkbcommon
    wayland
    fontconfig
    freetype
    vulkan-loader
    mesa
    libGL
  ];

  libPath = lib.makeLibraryPath guiLibs;

  src = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions [
      ../Cargo.toml
      ../Cargo.lock
      ../src
      ../tests
      ../assets
      ../packaging/plfin.desktop
      ../packaging/plfin.svg
      ../packaging/plfin-256.png
    ];
  };
in
rustPlatform.buildRustPackage {
  pname = "plfin";
  inherit version src;

  cargoLock.lockFile = ../Cargo.lock;
  cargoBuildFlags = [ "--locked" ];
  cargoTestFlags = [ "--locked" ];

  # Recent nixpkgs cargo setup hooks force crates to link against system
  # libraries (OPENSSL_NO_VENDOR=1, LIBSQLITE3_SYS_USE_PKG_CONFIG=1). PLFIN
  # relies on rusqlite's bundled-sqlcipher-vendored-openssl feature, so keep
  # the vendored OpenSSL/SQLCipher build instead of using system libraries.
  dontCargoUseSystemLibs = true;

  nativeBuildInputs = [
    pkg-config
    makeWrapper
    perl
  ];

  buildInputs = guiLibs;

  postInstall = ''
    mkdir -p $out/share/applications \
             $out/share/icons/hicolor/scalable/apps \
             $out/share/icons/hicolor/256x256/apps
    sed -e "s|__OUT__|$out|g" packaging/plfin.desktop \
      > $out/share/applications/com.plfin.PLFIN.desktop
    install -Dm644 packaging/plfin.svg \
      $out/share/icons/hicolor/scalable/apps/plfin.svg
    install -Dm644 packaging/plfin-256.png \
      $out/share/icons/hicolor/256x256/apps/plfin.png
    wrapProgram $out/bin/plfin \
      --prefix LD_LIBRARY_PATH : "${libPath}" \
      --set XKB_CONFIG_ROOT "${xkeyboard-config}/share/X11/xkb"
  '';

  passthru = {
    inherit guiLibs;
  };

  meta = {
    description = "A polished desktop accounting and invoicing application built with iced";
    homepage = "https://github.com/PLFIN/PLFIN";
    license = lib.licenses.gpl3Only;
    platforms = lib.platforms.linux;
    mainProgram = "plfin";
  };
}
