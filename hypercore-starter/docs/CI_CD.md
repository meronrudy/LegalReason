# CI/CD pipeline and releases

Workflow: [github.actions()](.github/workflows/ci.yml:1)
- rust job
  - cargo fmt --check, cargo clippy -D warnings, cargo test --workspace
- python-ffi job
  - Python 3.9, maturin develop -m python/hypercore/pyproject.toml
  - Import checks: hypercore, hypercore_sdk
  - Run example: examples/orchestrated_reasoning.py
- python-wheel job
  - maturin build -m crates/engine_ffi/Cargo.toml --release
  - Upload wheel artifacts (target/wheels/*.whl)

Release process
1) Bump versions (Cargo.toml crates, python/hypercore/pyproject.toml)
2) Update [CHANGELOG.md](../CHANGELOG.md)
3) Tag and push (e.g., v0.1.1)
4) CI produces wheels; attach to release if needed