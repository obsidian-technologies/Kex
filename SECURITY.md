# Security policy

## Reporting a vulnerability

Please do not open a public issue for security-sensitive reports. Use GitHub's
private vulnerability reporting for the repository, or contact the maintainers
at `contact@obsidian-technology.dev`.

Include:

- A description of the issue and its impact
- Steps to reproduce or a minimal `.kx` example
- The Kex version (`kex --version`) and platform
- Any suggested fix

We will acknowledge the report, investigate, and coordinate a fix and disclosure
timeline with you.

## Scope

Kex runs local scripts with the privileges of the invoking user. The engine is
not a sandbox. A script can read/write files, start processes and, through
`kexco`, start a local HTTP server. Do not run untrusted Kex scripts with
elevated privileges.

Relevant areas include:

- The parser, evaluator and file/environment builtins
- The package installer (`kex pack install`) and archive handling
- The `kexco` host bridge and local HTTP server
- The Windows installer and `PATH` modification

## Supported versions

Security fixes are made on the current release line. Rebuild from the latest
`main` when possible.
