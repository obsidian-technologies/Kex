# Troubleshooting

## `kex` is not recognized

The installer adds `%ProgramFiles%\KexEngine` to the machine `PATH`. Open a new
terminal after installing. If you built from source, add the directory containing
`kex.exe` to `PATH` or call it with its full path.

## `kexco` cannot find its host

`kexco` requires Node.js on `PATH`. Check with `node --version`. The engine looks
for `kexco.host.js` next to the script, in local ancestor `kexco/` folders, in
the installed pack and next to the executable. Set `KEXCO_HOST` to an absolute
path to override discovery, or `KEX_NO_HOST=1` to disable the bridge.

## A package install fails

Inspect the registry and the install location:

```sh
kex pack list
kex pack info <name>
kex pack path
```

A local folder can be installed directly with `kex pack install ./path`. Set
`KEX_HOME` to choose a different pack directory.

## Syntax errors

Run `kex check file.kx` or `kex build .` to validate files without executing
them. Errors include the phase, line and column. `kex fmt --check` finds
whitespace issues.

## Windows desktop apps do not open

`magicwand` is Windows-only. `winapp_ready()` returns `false` on other platforms
and the wrappers raise a clear error. On Windows, make sure the script calls
`run(win)` and does not exit before the message loop.

## Tests pass locally but fail in CI

CI runs the Rust unit tests, clippy and the Kex script suite. The `kexco` tests
need Node.js. The `magicwand` smoke test is Windows-only. Run the individual
failing script manually with `kex tests/<name>.kx` to see the assertions.

## Clearing package state

Packages live in:

1. `$KEX_HOME/pack`
2. `%LOCALAPPDATA%\kex\pack` (Windows)
3. `~/.kex/pack`

Remove the relevant package directory with `kex pack remove <name>` rather than
deleting the whole tree.
