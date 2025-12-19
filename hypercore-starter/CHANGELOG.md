# Changelog

## 0.1.0 (MVP)
- Rust engine_core: graph freeze/thaw, neighbors; deterministic metering; provenance integration; license hook
- settlement_core: value_flow intents; double-entry posting with share split; windowed netting; Merkle root/proofs
- engine_ffi: PyO3 ABI3 cp39; Engine.run_reasoning + get_meter; Settlement APIs; macOS linking build.rs
- Python: hypercore_sdk Session + OrchestratorEngine/Settlement; examples
- CI: Rust fmt/clippy/tests; maturin develop check; wheel artifacts
- Docs: architecture, metering, settlement, FFI/Python, build, CI/CD, security/licensing