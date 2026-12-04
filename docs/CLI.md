# Kex CLI reference

Run `kex --help` for the built-in summary. Exit codes are `0` for success, `1`
for a lexer/parser/runtime/package error, and `2` for a command-line usage error.

## Scripts

```text
kex <file.kx>              run a script
kex run <file.kx>          run a script
kex check <file.kx>        parse a script without running it
kex build [path]           validate every .kx file under a file or directory
kex test [path]            run .kx test scripts and print a summary
kex fmt [--check] [path]   conservative whitespace formatting
```

`kex build` is a validation command, not a native compiler. It reports every
syntax error with `file:line:column` and returns non-zero if any file fails.

`kex test` runs each `.kx` file in `tests/` (or the given path) in a fresh
runtime. A script passes when it exits normally with code `0`. It prints a
summary and returns non-zero if any script fails.

`kex fmt` trims trailing whitespace outside string literals, normalizes the
final newline and preserves CRLF or LF line endings. Use `--check` to report
files that would change without writing them.

## Web server

```text
kex serve <file.kx> [options]
```

| Option | Meaning |
| --- | --- |
| `--port N`, `-p N` | Port passed as `KEX_PORT` (default `8080`) |
| `--host ADDR`, `-H ADDR` | Bind address passed as `KEX_HOST` (default `127.0.0.1`) |
| `--root DIR` | Static file root passed as `KEXCO_ROOT` (default: script directory) |

`kex serve` requires the `kexco` package and Node.js.

## Project scaffolding

```text
kex new web <dir>          starter website
kex new app <dir>          native Windows desktop app
```

Existing files are skipped, never overwritten.

## Standard library

```text
kex builtins               list builtins
kex stdlib                 alias for builtins
```

## Packages

```text
kex pack install <name|path|url>   install a package
kex pack list                      list installed packages
kex pack info <name>               show package metadata
kex pack remove <name>             uninstall a package
kex pack update [name]             reinstall a package or list the registry
kex pack search [text]             search the registry
kex pack path                      print the pack directory
kex pack home                      print the Kex home directory
kex pack host                      report host bridge status
```

Aliases: `kex kx`, `kex pkg`. `install` aliases `i` and `add`; `list` aliases
`ls`; `info` aliases `show`; `remove` aliases `uninstall` and `rm`.

## Version

```text
kex --version
kex -v
kex version
```
