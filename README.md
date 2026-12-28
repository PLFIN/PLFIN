<p align="center">
  <img src="./assets/plfin-light.svg#gh-dark-mode-only" alt="PLFIN logo" width="240">
  <img src="./assets/plfin-dark.svg#gh-light-mode-only" alt="PLFIN logo" width="240">
</p>

<h1 align="center">PLFIN</h1>

<p align="center">
  <strong>Offline-first desktop accounting and invoicing for small businesses.</strong>
</p>

<p align="center">
  <a href="https://github.com/PLFIN/PLFIN/actions/workflows/ci.yml"><img src="https://github.com/PLFIN/PLFIN/actions/workflows/ci.yml/badge.svg" alt="CI status"></a>
  <a href="https://github.com/PLFIN/PLFIN/actions/workflows/release.yml"><img src="https://github.com/PLFIN/PLFIN/actions/workflows/release.yml/badge.svg" alt="Release workflow status"></a>
  <a href="https://github.com/PLFIN/PLFIN/releases/latest"><img src="https://img.shields.io/github/v/release/PLFIN/PLFIN?sort=semver" alt="Latest release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--only-blue.svg" alt="License: GPL-3.0-only"></a>
</p>

PLFIN is a native desktop application for invoices, clients, expenses, payments,
and financial reports. It stores everything locally, needs no account or network
connection, and produces print-ready PDFs.

Built in Rust with [iced](https://iced.rs).

![PLFIN dashboard preview](./assets/screenshots/plfin-dashboard.png)

Refer to [Screenshots](./assets/screenshots/) for more PLFIN visual details and information.

## Features

- **Invoicing** — line items, catalog quick-add, tax rates, percent or flat
  discounts, partial payments, status tracking, and PDF export with branded
  headers, logos, payment details, QR codes, and watermarks.
- **Accounting** — expense tracking, profit-and-loss reporting, revenue trends,
  outstanding invoices, client statements, and CSV export.
- **Clients and catalog** — reusable client records and product/service items
  with contact, tax, and pricing details.
- **Local-first data** — SQLite storage, automatic daily snapshots, validated
  restore, JSON export, an append-only audit trail, and optional SQLCipher
  encryption with a recovery key.
- **Desktop experience** — Catppuccin Latte (Paper) and Mocha (Ink) themes,
  adjustable zoom, keyboard-friendly forms, and sharp, distraction-free layouts.
- **Cross-platform** — native builds for Linux, macOS, and Windows.

## Install

Download the latest package from
[Releases](https://github.com/PLFIN/PLFIN/releases).

| Platform | Package |
|----------|---------|
| Linux x86_64 | `plfin-<version>-x86_64.AppImage` (recommended) |
| Linux x86_64 | `plfin-<version>-linux-x86_64.tar.gz` |
| Windows x86_64 | `plfin-<version>-windows-x86_64.zip` |
| macOS arm64 | `plfin-<version>-macos-arm64.dmg` |
| macOS x86_64 | `plfin-<version>-macos-x86_64.dmg` |

### Requirements

- **Linux:** x86_64 with a Wayland session. PLFIN is Wayland-only on Linux. The
  AppImage bundles its GUI runtime libraries; the tarball needs
  `libxkbcommon` and `libwayland-client`, and both need host GPU drivers.
- **macOS:** macOS 11 or newer on Apple silicon or Intel.
- **Windows:** 64-bit Windows x86_64. No installer or administrator rights are
  required.
- **Nix:** Linux x86_64 or aarch64 with flakes enabled, and a Wayland session
  (see [Nix](#nix)).

### Linux

AppImage (recommended):

```bash
chmod +x plfin-<version>-x86_64.AppImage
./plfin-<version>-x86_64.AppImage
```

Tarball:

```bash
tar -xzf plfin-<version>-linux-x86_64.tar.gz
cd plfin-<version>-linux-x86_64
./plfin
```

The tarball also includes `install.sh` for installing into `~/.local` (or a
custom `PREFIX`).

### macOS

Open the DMG and drag **PLFIN** into **Applications**. If macOS blocks an
unsigned build on first launch, right-click the app and choose **Open**.

### Windows

Extract the ZIP and run `plfin.exe`. If Microsoft Defender SmartScreen appears,
choose **More info** → **Run anyway**.

### Nix

PLFIN ships a Nix flake with packages for Linux x86_64 and aarch64, an
application entry point, an overlay, and a development shell. It works on NixOS
and on any other Linux installation using Nix with flakes; the package itself
is Linux-only.

The examples below use flakes. If `nix` reports that the `flake` command is
disabled, enable flakes first. On NixOS, add this to your configuration:

```nix
nix.settings.experimental-features = [ "nix-command" "flakes" ];
```

For a standalone Nix installation, add the same setting to
`~/.config/nix/nix.conf`.

#### Run without installing

```bash
nix run github:PLFIN/PLFIN
```

#### Install into your profile

```bash
nix profile install github:PLFIN/PLFIN
plfin
```

Use `nix profile list` to see the installed entry and its path. To update it
later, run `nix profile upgrade` with the entry name reported by
`nix profile list`.

#### Declarative NixOS installation

Add PLFIN as a flake input and include the package in
`environment.systemPackages`:

```nix
{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    plfin = {
      url = "github:PLFIN/PLFIN";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = { nixpkgs, plfin, ... }: {
    nixosConfigurations.my-host = nixpkgs.lib.nixosSystem {
      system = "x86_64-linux"; # or "aarch64-linux"
      modules = [
        ({ pkgs, ... }: {
          environment.systemPackages = [
            plfin.packages.${pkgs.stdenv.hostPlatform.system}.default
          ];
        })
      ];
    };
  };
}
```

Then apply the configuration as usual:

```bash
sudo nixos-rebuild switch --flake .#my-host
```

Alternatively, use the overlay inside a flake module:

```nix
({ pkgs, ... }: {
  nixpkgs.overlays = [ plfin.overlays.default ];
  environment.systemPackages = [ pkgs.plfin ];
})
```

For a flake-based Home Manager configuration, add the package to
`home.packages`:

```nix
home.packages = [
  inputs.plfin.packages.${pkgs.stdenv.hostPlatform.system}.default
];
```

#### Build from a local checkout

```bash
git clone https://github.com/PLFIN/PLFIN.git
cd plfin
nix build
./result/bin/plfin
```

The Nix package wraps the binary with its required Wayland, font, and Vulkan
libraries and sets `XKB_CONFIG_ROOT`, so it works on NixOS without extra
environment setup. You still need a running Wayland compositor and working GPU
drivers.

#### Development shell

```bash
nix develop
cargo run
```

You can also enter the shell directly from the repository URL with
`nix develop github:PLFIN/PLFIN`. The shell provides Rust, Cargo, Clippy,
Rustfmt, `rust-analyzer`, and the GUI libraries needed to build and run PLFIN.
It also sets `LD_LIBRARY_PATH` and selects the Vulkan backend for local
development.

### Verify a download

Every release publishes `SHA256SUMS.txt` for the packaged artifacts. Compare the
hash of your downloaded file with the matching line:

```bash
sha256sum plfin-<version>-x86_64.AppImage
# macOS: shasum -a 256 plfin-<version>-macos-arm64.dmg
```

With the [GitHub CLI](https://cli.github.com), you can also verify the release
artifact's build provenance attestation:

```bash
gh attestation verify plfin-<version>-x86_64.AppImage --repo PLFIN/PLFIN
```

## Quick start

1. Open **Settings** and enter your company details, currency, tax defaults,
   logo, and payment details.
2. Add clients and a few reusable items or services.
3. Create an invoice, add line items, and export its PDF.
4. Record payments as they arrive. Balances and statuses update automatically.
5. Use **Reports** for profit and loss, outstanding invoices, client statements,
   and CSV exports.

## Data and security

PLFIN keeps all business data on your machine:

- **Local SQLite database** stored in the platform data directory.
- **Automatic daily snapshots**, retaining the twelve newest backups, plus
  manual backup, validated restore, and JSON export from **Settings → Data
  safety**.
- **Append-only audit log** recording creates, updates, and deletes for
  invoices and payments.
- **Optional SQLCipher encryption** from **Settings → Encryption**, with a
  recovery key shown once.

On Unix, PLFIN creates data directories with owner-only permissions (`0700`)
and data files with `0600`. If you enable encryption, store the passphrase and
recovery key separately from the database and its backups: losing both makes
the data unrecoverable.

See [docs/database.md](docs/database.md) for storage paths, schema details,
backup behavior, and encryption design.

## Configuration

Themes and zoom are configured from the sidebar and persisted in `prefs.toml`.
On first run PLFIN creates a template in its data directory:

```toml
theme = "paper" # "paper" or "ink"
zoom = 100
```

- **Paper** is Catppuccin Latte and the default theme.
- **Ink** is Catppuccin Mocha.
- Zoom is clamped to `80..=300` and resets to `100%`.
- Legacy custom color sections in `prefs.toml` are ignored.

See [docs/theme.md](docs/theme.md) for theme details, file locations, and zoom
keyboard shortcuts.

## Build from source

Prerequisites:

- Stable Rust and Cargo (`rust-toolchain.toml` pins the channel and components)
- Git
- Platform build dependencies listed below

```bash
git clone https://github.com/PLFIN/PLFIN.git
cd PLFIN
cargo build --release --locked
./target/release/plfin
```

With Nix:

```bash
nix develop
cargo build --release --locked
```

### Platform build dependencies

**Linux (Debian/Ubuntu):**

```bash
sudo apt-get install -y --no-install-recommends \
  pkg-config \
  libxkbcommon-dev xkb-data \
  libwayland-dev \
  libfontconfig1-dev libfreetype6-dev \
  libvulkan-dev libgl1-mesa-dev libegl1-mesa-dev
```

**macOS:** install the Xcode Command Line Tools.

**Windows:** install the MSVC Rust toolchain and the Visual Studio C++ build
tools.

## Development

Run the same checks as CI:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --all-targets --locked
```

CI runs formatting, Clippy, tests, and a dependency security audit, and builds
and tests release binaries on Linux, Windows, and macOS. Releases are built
from `v*` tags; see [docs/releasing.md](docs/releasing.md) for the release
process and generated release notes.

See [CONTRIBUTING.md](CONTRIBUTING.md) for contribution guidelines and coding
standards.

## Documentation

- [Architecture](docs/architecture.md) — module map, layers, and screen layout
- [Database](docs/database.md) — storage, schema, backups, and encryption
- [Themes and preferences](docs/theme.md) — Catppuccin themes and `prefs.toml`
- [Releasing](docs/releasing.md) — release checklist, CI pipeline, and notes
- [Contributing](CONTRIBUTING.md) — development workflow and standards
- [License](LICENSE) — GPL-3.0-only

## License

PLFIN is licensed under the GNU General Public License v3.0 only
(`GPL-3.0-only`). See [LICENSE](LICENSE).
