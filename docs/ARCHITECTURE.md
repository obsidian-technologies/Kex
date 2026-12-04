# Kex architecture

Kex is a small, dependency-free tree-walking interpreter written in Rust. The
engine is a single binary (`kex.exe` on Windows) and the language libraries are
plain `.kx` packages that are discovered at runtime.

This document describes the components and how they fit together. It is meant
for contributors who need to change the engine without breaking the language or
the installed libraries.

## Components

```
kex/
  src/main.rs       CLI entry point, command dispatch, scaffolder, test/build/fmt
  src/lexer.rs      source -> tokens (keywords, literals, operators, comments)
  src/parser.rs     tokens -> AST (statements and expressions)
  src/ast.rs        AST types shared by the parser and runtime
  src/runtime.rs    tree-walking interpreter, scopes, closures, imports
  src/value.rs      runtime values, objects, ranges, comparison and formatting
  src/builtins.rs   standard-library functions and method dispatch
  src/error.rs      Signal (break/continue/error/exit), scopes and error helpers
  src/host.rs       optional Node.js host bridge for kexco
  src/json.rs       dependency-free JSON parser/encoder
  src/pack.rs       package registry, install/remove, package discovery
  src/winapp.rs     native Win32 window/control builtins (magicwand)
  src/registry.json package registry compiled into the binary
```

The engine deliberately has no external crates. That keeps builds reproducible
and the release binary self-contained.

## Execution pipeline

1. `main::run_script` reads the source and creates a `Runtime`.
2. `runtime::compile` runs the lexer and parser.
3. `Runtime::execute` walks the AST statement by statement.
4. `Runtime::exec_statement` implements control flow, declarations, imports and
   calls. `Runtime::eval_expr` evaluates expressions.
5. Values are represented by `KexValue`. Objects use insertion-ordered
   `KexObject` entries so key order is stable.
6. Errors are non-local signals (`Signal::Error`). They can be caught by
   `try` / `catch`, except `Signal::Exit` which always terminates the process.
7. `annotate` adds the statement line to an error the first time it surfaces.
   Diagnostics should always include a source location.

## Scopes and closures

`Runtime::env` is a stack of shared frames (`Rc<RefCell<HashMap<...>>>`). A
function captures the frame stack it was declared in, which gives closures
read/write access to their defining scope. `const` names are tracked separately
so assignment can be rejected without changing the value representation.

## Standard library

`builtins::BUILTINS` is a static table of `(name, description, implementation)`.
`Runtime::get_var` falls back to this table when a name is not found in a local
scope, so user declarations always shadow builtins. Method syntax is handled by
`builtins::call_method`; mutating methods write their result back to a simple
receiver variable.

The CLI exposes the table through `kex builtins` and `kex stdlib`.

## Libraries and packages

- `kexco/` is the web library. `kexco.kx` is the Kex-facing API. It requires a
  Node.js host (`kexco/lib/kexco.host.js`) for browser/server work and falls back
  to the headless adapter in `kexco/lib/kexco.js`.
- `magicwand/` is the native Windows desktop library. It wraps the `winapp_*`
  builtins in `kex/src/winapp.rs` and has no Node or browser dependency.
- Packages are resolved by `pack.rs`. The embedded `registry.json` makes
  `kex pack install kexco` and `kex pack install magicwand` work offline. Local
  folders and archives are supported as well.
- `import "name"` runs a module once and copies its top-level declarations into
  the importing scope. Module lookup checks the script directory, local `kexco`
  folders, installed packs and the directory next to the executable.

## Host bridge

When a package declares a `host` script, `host.rs` spawns the host process and
exchanges one JSON object per line. Values use the tagged codec documented in
[PROTOCOL.md](PROTOCOL.md). The runtime remains in charge of control flow; the
host only provides services (DOM, timers, storage, HTTP).

## CLI surface

- `kex run/check/build/test/fmt` operate on scripts and projects.
- `kex serve` sets `KEX_PORT`, `KEX_HOST` and `KEXCO_ROOT` and runs a script.
- `kex new web|app` scaffolds projects without overwriting existing files.
- `kex pack` manages packages in `%LOCALAPPDATA%\kex\pack` (or `KEX_HOME`).
- `kex builtins` lists the standard library.

`kex build` validates every `.kx` file in a path. It does not emit native
binaries; Kex is an interpreter. `kex test` runs `.kx` test scripts and returns a
non-zero exit code if any fail. `kex fmt` is a conservative whitespace formatter;
it never rewrites syntax and preserves the contents of string literals.

## Testing

Rust unit tests live in `kex/src/main.rs` under `#[cfg(test)]`. Language and
library tests are `.kx` scripts in `tests/` and are executed with `kex test`.
The GitHub Actions workflow runs formatting, clippy, unit tests and the Kex
script suite.

## Installer

The Windows installer is built with NSIS (`installer/kex.nsi`). It installs the
binary, libraries, examples and documentation, updates the system `PATH`,
registers an uninstaller and supports in-place upgrades. See
[INSTALLER.md](INSTALLER.md) for the build and verification procedure.
