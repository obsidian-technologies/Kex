## Summary

Describe the problem and the change.

## Type of change

- [ ] Bug fix
- [ ] Compiler/runtime improvement
- [ ] CLI improvement
- [ ] Library improvement (no public interface removed)
- [ ] Documentation
- [ ] Packaging/installer
- [ ] CI/tooling

## Verification

List the commands you ran and their results:

```text
cargo fmt --manifest-path kex/Cargo.toml -- --check
cargo clippy --manifest-path kex/Cargo.toml -- -D warnings
cargo test --manifest-path kex/Cargo.toml
kex\target\release\kex.exe test
kex\target\release\kex.exe build .
kex\target\release\kex.exe fmt --check .
```

## Compatibility

- [ ] Existing Kex syntax is unchanged
- [ ] Existing library modules and public names are preserved
- [ ] Existing CLI commands still work
- [ ] I added or updated tests for this change

## Notes

Anything reviewers should know, including known limitations or follow-up work.
