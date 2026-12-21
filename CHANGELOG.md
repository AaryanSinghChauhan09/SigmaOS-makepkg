# Changelog

## Unreleased

### Added

- add --key and --skippgpcheck flags (2026-12-03, `191eda4`)
- pkgver/prepare/check hooks, -C/-d/--verifysource/--check flags (2026-12-03, `1306fa2`)
- --sign package GPG signing + native install path (2026-12-03, `d6b51b6`)
- add --packagelist, --repackage, --allsource; fix build bugs (2026-12-03, `f2c83ff`)
- add makepkg -g/--geninteg checksum regeneration (2026-12-03, `d81d046`)
- add .SRCINFO generation + --printsrcinfo CLI (2026-12-03, `00ba9d7`)
- verify sha256sums on downloaded sources (makepkg parity) (2026-12-03, `6d5ab5f`)
- Add CONTRIBUTING.md (2026-12-02, `9bb8daf`)
- Add SECURITY.md (2026-12-02, `5915557`)
- Add docs directory (2026-12-02, `ba76676`)
- Add CHANGELOG.md (2026-12-02, `4f7f14d`)
- add sigmaos-makepkg package builder (2026-11-29, `f6853ec`)
- Add .gitignore policy: *.md files moved to Wikis (2026-11-20, `a60cdc0`)
- Add README and LICENSE (2026-11-16, `7f9a3cb`)
- real PKGBUILD parser — arch/name/ver validation, sources+hashes, render (2026-11-14, `aaec67c`)

### Fixed

- add missing package description (2026-12-07, `f00dd62`)
- generate .PKGINFO in package archives + env/arch parsing fixes (2026-12-04, `435e73b`)
- repair/complete COMPONENT.toml description (2026-12-01, `48f41d2`)
- correct double-quoting in render() for source and optdepends (2026-11-29, `9a73064`)
- Fix clippy warnings: rename X86_64_V3 to X86_64V3, use strip_prefix (2026-11-29, `4d97e8d`)
- add shebang and exec bit to tools-sigmaos.sh (2026-11-29, `cbf401a`)
- replace phantom Component boilerplate in main.rs with compiling entry (2026-11-17, `fe44112`)

### Changed

- Normalize license to GPL-3.0-or-later (2026-12-02, `a053216`)
- Forbid unsafe code at crate level (2026-12-02, `de3eb7d`)
- Wire sigmaos-makepkg CLI to builder script (2026-11-29, `d673302`)
- Apply cargo fmt (2026-11-29, `574621a`)
- Update wiki: Standardize format with AAA pattern, principles, architecture (2026-11-22, `8f4a319`)
- Remove wiki staging files (docs live in GitHub Wiki) (2026-11-21, `dad3372`)
- Initial wiki content for SigmaOS-SigmaOS-makepkg component (2026-11-20, `86ccc31`)
- Initial wiki content for SigmaOS-SigmaOS-makepkg component (2026-11-20, `cbe1dbf`)
- Forbid unsafe code (memory safety) (2026-11-08, `c351c59`)
- Expose Component::name() to silence dead_code warning (2026-11-08, `5672b65`)
- Initial commit: SigmaOS-makepkg repository structure (2026-10-28, `13e7ed2`)
