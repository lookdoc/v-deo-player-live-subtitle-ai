---
name: build-windows-release
description: Build, package, and verify CineSub AI Windows .exe installer via GitHub Actions and Inno Setup 6. Use when cutting a release, debugging CI Windows builds, or updating packaging/windows/cinesub-player.iss.
---

# Build Windows Release (CineSub AI)

Because this development workspace may run on Linux without `ISCC.exe` or MSVC, Windows `.exe` installers are compiled on GitHub Actions `windows-latest`.

## Steps
1. Verify Cargo build and unit tests locally:
   ```bash
   cargo test --lib
   cargo build --release
   ```
2. Verify all asset paths referenced in `packaging/windows/cinesub-player.iss` exist in `assets/`.
3. Check `.github/workflows/build.yml` and `.github/workflows/release.yml` remain aligned with `Cargo.toml` version and binary name (`cinesub-player.exe`).
4. Push to `main` (for CI artifact build) or push a semver tag (`vX.Y.Z`) to publish a GitHub Release with `CineSubAI-Setup-x86_64.exe` and `SHA256SUMS`.
5. Monitor the workflow with `gh run list --limit 5` and inspect failures with `gh run view <id> --log-failed`.
