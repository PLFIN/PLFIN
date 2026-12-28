# Releasing

PLFIN releases are built and published by GitHub Actions. A release is triggered
by pushing a `v*` tag, or manually by running the **Release** workflow with an
existing tag.

## Release checklist

1. Make sure CI is green on the commit you intend to release.
2. Bump `version` in `Cargo.toml`.
3. Run the checks locally:

   ```bash
   cargo fmt --all -- --check
   cargo clippy --all-targets --locked -- -D warnings
   cargo test --all-targets --locked
   ```

4. Commit the version bump and any release documentation updates.
5. Create and push a tag matching the new version:

   ```bash
   git tag -a v0.4.0 -m "Release v0.4.0"
   git push origin v0.4.0
   ```

The workflow validates that the tag is exactly `v` followed by the
`Cargo.toml` version. A mismatch fails the release before any packages are
published.

## Pipeline

| Job | Purpose |
|-----|---------|
| `validate` | Verifies the tag/version match and runs formatting, Clippy, and tests |
| `linux` | Builds the Linux tarball and AppImage, checksums, and build provenance |
| `windows` | Builds the Windows ZIP, optional Authenticode signing, and provenance |
| `macos` | Builds arm64 and x86_64 DMG/ZIP bundles, optional signing/notarization, and provenance |
| `release` | Downloads artifacts, creates combined checksums, generates release notes, and publishes the GitHub Release |

Artifacts are retained for seven days between jobs. The final release job
uploads the platform packages and `SHA256SUMS.txt` to the GitHub Release.

## Release notes

Release notes are generated automatically in the `release` job from the Git
history at the tagged commit. The generator:

1. Finds the previous tag that is an ancestor of the release tag.
2. Falls back to the newest other version tag if no ancestor tag exists.
3. Uses the repository's first commit as the starting point when no previous
   tag exists.
4. Lists each commit subject with its short and full hash link plus author.

The body begins with `# PLFIN <tag>` and `## Changes since <previous-tag>`.
Commit subjects therefore become user-facing release notes; follow the
guidance in [CONTRIBUTING.md](../CONTRIBUTING.md#commit-messages).

To re-run a release for an existing tag, open **Actions → Release → Run
workflow** and enter the tag, for example `v0.3.0`. The release job updates the
existing GitHub Release with the rebuilt notes and assets.

## Optional signing secrets

Unsigned builds work on all platforms, with the usual first-launch warnings on
macOS and Windows. Optional repository secrets enable signing:

| Platform | Secrets |
|----------|---------|
| Windows | `WINDOWS_CERTIFICATE_PFX`, `WINDOWS_CERTIFICATE_PASSWORD` |
| macOS | `APPLE_CERTIFICATE_P12`, `APPLE_CERTIFICATE_PASSWORD`, `APPLE_SIGNING_IDENTITY`, `APPLE_ID`, `APPLE_TEAM_ID`, `APPLE_APP_PASSWORD` |

macOS notarization runs when the certificate and `APPLE_ID` are configured.

## Local packaging

The same packaging scripts used by the release workflow can be run locally:

```bash
# Linux tarball
./packaging/linux/package.sh

# Linux AppImage (requires appimagetool)
./packaging/linux/appimage.sh

# Windows ZIP (PowerShell)
pwsh -File packaging/windows/package.ps1

# macOS app bundle, DMG, and ZIP
./packaging/macos/make_app.sh --dmg --zip
```
