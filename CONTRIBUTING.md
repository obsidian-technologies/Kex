# Contributing to Kex

Thanks for helping improve Kex. The project is a small Rust interpreter plus a
set of `.kx` libraries. Please preserve the existing language syntax and public
library interfaces.

## Development setup

- Rust stable (the project has no external crate dependencies)
- Node.js for the `kexco` web library and its tests
- NSIS 3 for the Windows installer (optional unless you touch packaging)

```powershell
cargo build --release --manifest-path kex/Cargo.toml
kex\target\release\kex.exe tests\language_features.kx
kex\target\release\kex.exe tests\stdlib.kx
```

## Checks

Run these before opening a pull request:

```powershell
cargo fmt --manifest-path kex/Cargo.toml -- --check
cargo clippy --manifest-path kex/Cargo.toml -- -D warnings
cargo test --manifest-path kex/Cargo.toml
kex\target\release\kex.exe test
kex\target\release\kex.exe build .
kex\target\release\kex.exe fmt --check .
```

## Language changes

- Do not change the public syntax, keywords or operators.
- Do not remove working features or library modules.
- Add a Kex test script or a Rust unit test for every behavior change.
- Keep compiler/runtime diagnostics actionable and include a source location.

## Library changes

`kexco` and `magicwand` are protected public libraries. You may fix bugs, improve
documentation and add examples, but preserve existing names and behavior where
possible. Do not delete modules because they look old.

## Pull requests

- Keep changes focused.
- Describe the problem and the fix.
- Include the commands you ran and their results.
- Do not include generated build artifacts unless the change specifically
  updates a tracked release artifact.

## Release checklist

1. Update the version in `kex/Cargo.toml`, `installer/kex.nsi` and
   `vscode-extension/package.json` together.
2. Run the full checks above.
3. Build `kex/target/release/kex.exe`.
4. Build the VS Code extension if its sources changed.
5. Build the installer with `makensis installer/kex.nsi`.
6. Verify the installer payload with 7-Zip.
7. Update `CHANGELOG.md`.
