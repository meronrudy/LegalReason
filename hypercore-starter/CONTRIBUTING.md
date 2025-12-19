# Contributing

- Use feature branches and PRs. Keep changes small and testable.
- Run `cargo fmt`, `cargo clippy -D warnings`, and `cargo test --workspace` before submitting.
- For Python packaging changes, validate with `maturin develop` and run examples.
- Update docs and [CHANGELOG.md](CHANGELOG.md) for user-visible changes.
- Security-sensitive changes: document in [docs/SECURITY_LICENSE.md](docs/SECURITY_LICENSE.md).