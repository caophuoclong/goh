---
id: install
title: Install and setup
status: stable
since: 1.0.0
updated: 2026-12-08
area: tooling
platforms: [macos, linux, windows]
commands: [goh setup, goh init]
env: [GOH_BIN, GOH_RC]
---

# Install and setup

One command installs goh and its shell integration; `goh setup` adds or removes exactly one marked block.

## Behaviour

- `install.sh` picks the package for the system, checks its SHA-256, installs to `~/.local/bin` (`GOH_BIN`) and
  adds one block to `~/.zshrc`, `~/.bashrc` or fish's `config.fish`; `--uninstall` removes exactly that.
- Windows: `irm https://raw.githubusercontent.com/caophuoclong/goh/main/install.ps1 | iex` in PowerShell checks the
  package's SHA-256, installs to `%LOCALAPPDATA%\Programs\goh` (`GOH_BIN`), adds that folder to your user `PATH`, and
  adds one block to the profile of Windows PowerShell and, when installed, of PowerShell 7 (`GOH_RC` names one file
  instead). With no release package it builds from source (needs Rust and the Visual Studio C++ build tools).
- `install.ps1` options, when run as a file: `-Version`, `-FromSource`, `-Package FILE`, `-Wsl` (also install in WSL,
  `-Distro` picks one), `-NoProfile`, `-NoPath`, `-Uninstall`.
- Where the execution policy would not run a profile, `install.ps1` leaves that profile alone and says what to run; it
  never changes the policy.
- `goh setup --uninstall` keeps the file's line endings.
- Homebrew: `brew install caophuoclong/tap/goh && goh setup`.
- `--from-source` builds with cargo; on macOS it installs the signed `Goh.app` like a release.
- `--package FILE` installs a package already on disk (`goh-VERSION-TARGET.tar.gz`, as CI builds them), checked
  against `FILE.sha256` when that is next to it.
- Windows testing: CI's `goh-windows-test-kit` holds `goh-popup.exe` and the WSL package; its `install-test-kit.ps1`
  installs both without building (see [docs/windows-checklist.md](../windows-checklist.md)).

## Limits

- macOS and Linux have x86-64 and ARM packages; Windows has an x86-64 package (emulated on ARM).
- `goh ssh` is not available in the Windows build.
- `install.ps1 -Uninstall` removes the Windows side only; in WSL run `./install.sh --uninstall`.

## Changes

- unreleased: Windows packages and `install.ps1`; `goh setup --shell pwsh`.
- unreleased: `install.sh --package FILE` installs a package already on disk; CI builds a Windows test kit.
- unreleased: the Homebrew tap is now `caophuoclong/tap` (`brew install caophuoclong/tap/goh`).
- unreleased: `--from-source` installs a signed `Goh.app` on macOS; `goh-popup.app` from earlier versions is removed.
- 1.8.0: popup in Linux source installs.
- 1.1.0: `goh setup`.
- 1.0.1: SHA256SUMS check.
