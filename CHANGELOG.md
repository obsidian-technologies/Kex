# Changelog

All notable changes to Kex are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
semantic versioning for the CLI and libraries.

## [Unreleased]

### Added

- `kex build` validates every `.kx` file in a script or project and reports
  `file:line:column` diagnostics.
- `kex test` runs `.kx` test scripts and prints pass/fail totals.
- `kex fmt` / `kex fmt --check` provides conservative whitespace formatting that
  preserves string literals and line-ending style.
- Rust unit tests for arithmetic, closures, collections, diagnostics, JSON
  parsing and the formatter.
- NSIS-based Windows installer (`installer/kex.nsi`) with upgrade detection,
  PATH management, uninstall registration, payload integrity checks and optional
  VS Code extension installation.
- Architecture, CLI, language, installer and troubleshooting documentation.
- GitHub Actions CI and release workflows.
- Contributing, security and changelog documents.

### Changed

- Runtime errors now name the script that failed.
- JSON parsing rejects trailing data after the top-level value.
- The engine version is `1.0.0`, matching the installer and VS Code extension.
- Clippy warnings in the engine were resolved.
- The Inno Setup installer was replaced by the NSIS installer.

### Fixed

- The JSON parser silently accepted input such as `{} trailing`.

### Preserved

- All existing language syntax, keywords and operators.
- The `kexco` and `magicwand` libraries and their public interfaces.
- All existing tests, examples and documentation sections.

## [1.0.0] - 2026-12-04

Initial tracked release of the modernized engine and packaging. See the
repository history for earlier changes.
