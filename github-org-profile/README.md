<p align="center">
  <img src="assets/Obsidian%20Technology.png" alt="Obsidian Technology" width="160">
</p>

<h1 align="center">Obsidian Technology</h1>

<p align="center">
  Deterministic command-line software, language runtimes and developer infrastructure.
</p>

<p align="center">
  <a href="https://github.com/obsidian-technologies?tab=repositories">Repositories</a> ·
  <a href="https://obsidiantechnology.netlify.app/">Website</a> ·
  <a href="https://github.com/obsidian-technologies/Kex">Kex</a>
</p>

---

## What we build

Obsidian Technology builds developer tools that are fast, explicit and
dependable. We focus on native command-line software, language runtimes and the
infrastructure around them: predictable startup, clear diagnostics, reproducible
builds and no hidden runtime dependencies.

Our open-source work is public, versioned and MIT licensed unless a repository
states otherwise.

## Kex

Kex is a lightweight, interpreted programming language written in Rust. It ships
as a single self-contained engine, a Windows installer, standard libraries and a
VS Code extension.

- **Engine** — tokenizer, parser and tree-walking interpreter with no external
  Rust crate dependencies.
- **kexco** — web library with DOM, events, timers, storage, fetch and a local
  HTTP backend, bridged to a Node.js host when needed.
- **magicwand** — native Windows desktop apps through Win32, with no browser or
  Node.js host.
- **Tooling** — `kex new`, `run`, `check`, `build`, `test`, `fmt`, `serve` and a
  package manager (`kex pack`).
- **Editor support** — syntax highlighting, language configuration and the
  Kex Colorwave theme.

```kex
// hello.kx
kxout("Hello from Kex");

fn square(n) {
    return n * n;
}

for n in range(1, 4) {
    kxout(n, " squared is ", square(n));
}
```

Run it with:

```powershell
kex run hello.kx
```

### Install

Download the Windows installer from the
[Kex releases](https://github.com/obsidian-technologies/Kex/releases) page, or
build from source:

```powershell
git clone https://github.com/obsidian-technologies/Kex.git
cd Kex
cargo build --release --manifest-path kex/Cargo.toml
kex\target\release\kex.exe kex\main.kx
```

Node.js is only required for the `kexco` web library and its local server.
`magicwand` requires Windows.

## Featured repositories

| Repository | Purpose |
| --- | --- |
| [Kex](https://github.com/obsidian-technologies/Kex) | The Kex language engine, CLI, standard libraries, examples, tests and installer. |

Browse [all repositories](https://github.com/obsidian-technologies?tab=repositories)
for the current list.

## Technology

- **Rust** for the Kex engine and native CLI
- **Win32 / C** for the native Windows controls exposed by `magicwand`
- **JavaScript / Node.js** for the optional `kexco` host bridge
- **NSIS** for the Windows installer
- **GitHub Actions** for formatting, linting, tests, release builds and packaging

## Documentation

- [Kex README](https://github.com/obsidian-technologies/Kex/blob/main/README.md)
- [Language reference](https://github.com/obsidian-technologies/Kex/blob/main/docs/LANGUAGE.md)
- [CLI reference](https://github.com/obsidian-technologies/Kex/blob/main/docs/CLI.md)
- [Architecture](https://github.com/obsidian-technologies/Kex/blob/main/docs/ARCHITECTURE.md)
- [Installer](https://github.com/obsidian-technologies/Kex/blob/main/docs/INSTALLER.md)
- [Troubleshooting](https://github.com/obsidian-technologies/Kex/blob/main/docs/TROUBLESHOOTING.md)

## Contributing

Bug reports, compatibility reports and documentation fixes are welcome. Please
read [CONTRIBUTING.md](https://github.com/obsidian-technologies/Kex/blob/main/CONTRIBUTING.md)
before opening a pull request. Security-sensitive reports should follow
[SECURITY.md](https://github.com/obsidian-technologies/Kex/blob/main/SECURITY.md)
rather than a public issue.

## License

Kex is released under the MIT License. See the
[LICENSE](https://github.com/obsidian-technologies/Kex/blob/main/LICENSE) file.
