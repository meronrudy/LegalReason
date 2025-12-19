# Hypergraph–Manifold Legal Reasoning Engine

Internal developer guide for the Rust core + Python 3.9 bindings system that provides provenance-first, auditable reasoning over directed hypergraphs with deterministic metering and settlement-grade accounting.

Audience: Internal engineering teams building backend services, SDKs, and integrations on top of the engine.

Status: MVP 0.1.0

Table of contents
- 1. Overview and architecture
- 2. Repository layout and key components
- 3. Public APIs (Rust, FFI, Python SDK)
- 4. Environment setup and dependencies
- 5. Build workflows (Rust, FFI, Python wheels)
- 6. Testing (Rust workspace, golden, examples)
- 7. Metering contract and Stripe idempotency
- 8. Settlement: value_flow, ledger, netting, Merkle receipts
- 9. Error handling, logging, and security
- 10. Performance considerations
- 11. Integration patterns (services, orchestration)
- 12. CI/CD pipeline
- 13. Troubleshooting
- 14. Contribution guidelines
- 15. Licensing and compliance
- 16. Links and internal references

1) Overview and architecture
The system comprises a closed-source-friendly Rust core that owns:
- Canonical hypergraph representation (dynamic build state to frozen CSR-like query state) with freeze()/thaw()
- Reasoning primitives (MVP deterministic pass), provenance bundle generation, metering instrumentation
- Settlement subsystem: value_flow intents, double-entry ledger, windowed netting, Merkle receipts

Python provides orchestration via a thin PyO3 module plus a pure-Python SDK for session management and idempotency composition.

ASCII architecture
```
request/session -> Engine (Rust):
  DynamicGraph -> freeze() -> FrozenGraph
  FrozenGraph + ReasoningInput -> run_reasoning() -> ReasoningResult + Meter
  Meter -> raw JSON + Stripe lines
  Analysis export -> api_version + analysis_time
  (Optionally) value_flow intent emitted (app layer) ->
    Ledger::post (double-entry) -> entries (append-only)
    Netting (windowed) -> positions
    Merkle -> root + inclusion proof
```

2) Repository layout and key components
- crates/engine_core — core graph, provenance, metering, reasoning
- crates/settlement_core — value_flow, ledger, netting, Merkle
- crates/engine_ffi — PyO3 module `hypercore` (ABI3 cp39)
- python/hypercore — maturin project shipping compiled module and `hypercore_sdk`
- docs — architecture, metering, settlement, FFI, build, CI/CD, security/licensing
- examples — Python examples (FFI and SDK)

3) Public APIs (Rust, FFI, Python SDK)
Rust (selected):
- Reasoning: [rust.run_reasoning()](crates/engine_core/src/reasoning.rs:12)
  - Inputs: `&FrozenGraph`, `&ReasoningInput { claim: serde_json::Value, options: ReasoningOptions }`, `&mut Meter`
  - Output: `EngineResult<ReasoningResult>` (conclusions, explanation, provenance_bundle_id)
- Frozen graph lifecycle: [rust.FrozenGraph::neighbors()](crates/engine_core/src/graph.rs:150), [rust.FrozenGraph::thaw()](crates/engine_core/src/graph.rs:182)
- Meter export: [rust.Meter::snapshot()](crates/engine_core/src/meter.rs:59), [rust.Meter::to_stripe_meters()](crates/engine_core/src/meter.rs:82)
- Settlement primitives: [rust.Ledger::post()](crates/settlement_core/src/ledger.rs:46), [rust.net_positions()](crates/settlement_core/src/netting.rs:9), [rust.merkle_root()](crates/settlement_core/src/merkle.rs:19), [rust.prove()](crates/settlement_core/src/merkle.rs:41), [rust.verify()](crates/settlement_core/src/merkle.rs:73)

FFI (PyO3) module `hypercore`:
- Engine: [rust.Engine::run_reasoning()](crates/engine_ffi/src/lib.rs:72) -> JSON { analysis, meter, stripe_meters }
- Engine: [rust.Engine::get_meter()](crates/engine_ffi/src/lib.rs:92)
- Builder: [rust.HypergraphBuilder::add_rule_edge()](crates/engine_ffi/src/lib.rs:38), add_node(), freeze()
- Settlement: [rust.Settlement::create_value_flow()](crates/engine_ffi/src/lib.rs:113), [rust.Settlement::post_value_flow()](crates/engine_ffi/src/lib.rs:119), [rust.Settlement::close_window()](crates/engine_ffi/src/lib.rs:125), [rust.Settlement::prove()](crates/engine_ffi/src/lib.rs:133)

Python SDK (`hypercore_sdk`):
- Session(account_id, request_id, idempotency_key) [python.session()](python/hypercore/hypercore_sdk/session.py:1)
- OrchestratorEngine.run_reasoning(session, fg, claim, options) -> dict (Meter API shape) [python.orchestrator()](python/hypercore/hypercore_sdk/orchestrator.py:1)
- OrchestratorSettlement delegates FFI settlement methods

4) Environment setup and dependencies
- Rust stable toolchain (macOS, Linux, Windows)
- Python 3.9.x
- maturin >= 1.6, < 2.0
- macOS: Xcode CLT (clang, ld)
- Enterprise licensing (feature-gated): ENV ENGINE_LICENSE_KEY, ENGINE_LICENSE_PUBKEY

5) Build workflows (Rust, FFI, Python wheels)
Rust workspace tests:
```
cd hypercore-starter
cargo test --workspace
```
FFI develop install (local venv):
```
python3 -m venv .venv && source .venv/bin/activate
pip install -U pip "maturin>=1.6,<2.0"
maturin develop -m crates/engine_ffi/Cargo.toml
python -c "import hypercore, hypercore_sdk; print('ok', hypercore.__version__)"
```
Build release wheels:
```
maturin build -m crates/engine_ffi/Cargo.toml --release
# artefacts: target/wheels/*.whl
```

6) Testing (Rust workspace, golden, examples)
- Engine determinism and invariants: [hypercore-starter/crates/engine_core/tests/golden.rs](crates/engine_core/tests/golden.rs:1)
- Settlement window netting: [hypercore-starter/crates/settlement_core/tests/netting.rs](crates/settlement_core/tests/netting.rs:1)
- Merkle proof verification: [hypercore-starter/crates/settlement_core/tests/proof.rs](crates/settlement_core/tests/proof.rs:1)
- Python examples: [hypercore-starter/examples/orchestrated_reasoning.py](examples/orchestrated_reasoning.py:1), plus raw FFI demos under examples/

7) Metering contract and Stripe idempotency
- Required keys (deterministic):
  - hg.nodes.touched, hg.edges.touched, hg.support.paths, hg.runtime.ms, hg.statements.node, hg.statements.edge
- Stripe meter lines: stable order, units mapping in [rust.Meter::to_stripe_meters()](crates/engine_core/src/meter.rs:82)
- Idempotency composition in SDK: `"{idempotency_key}:{meter_key}"` [python.orchestrator()](python/hypercore/hypercore_sdk/orchestrator.py:1)

8) Settlement: value_flow, ledger, netting, Merkle
- value_flow id: sha256(canonical_json)
- Ledger: append-only, amounts split by contributor share_bps with banker's rounding [rust.Ledger::post()](crates/settlement_core/src/ledger.rs:46)
- Netting: RFC3339 window [start, end), aggregated per (counterparty, currency) [rust.net_positions()](crates/settlement_core/src/netting.rs:9)
- Merkle: root/proof/verify in [crates/settlement_core/src/merkle.rs](crates/settlement_core/src/merkle.rs:19)

9) Error handling, logging, and security
- Engine errors: [rust.EngineError](crates/engine_core/src/errors.rs:3) (Validation, Unsupported, Internal, LicenseInvalid, GraphState)
- FFI error mapping to PyRuntimeError [rust.py_err()](crates/engine_ffi/src/lib.rs:6)
- Tracing spans (instrument) in hot paths; enable via RUST_LOG=debug
- Security: input validation on graph and settlement; no panics across FFI boundary; enterprise license checks under feature flag [rust.check_license()](crates/engine_core/src/lib.rs:34)

10) Performance considerations
- Freeze to CSR-like representation before reasoning for cache locality
- Use release builds for Python wheels (`--release`)
- Avoid unnecessary allocations in hot loops; keep payloads as serde_json::Value at boundaries
- Decimal math via rust_decimal to avoid float issues; banker's rounding in splits
- Deterministic hashing for ids and provenance bundle ids

11) Integration patterns (services, orchestration)
- Recommended service wrapper: FastAPI (Python) calling SDK:
  - Create Session(account_id, request_id, idempotency_key)
  - Use OrchestratorEngine.run_reasoning to obtain Meter API-shaped response; persist raw meter JSON and Stripe lines
  - Create value_flows tied to provenance ids; post to ledger; net batches on schedule; persist Merkle roots and proofs

12) CI/CD pipeline
- Workflow: [github.actions()](.github/workflows/ci.yml:1)
  - rust: fmt, clippy -D warnings, tests
  - python-ffi: maturin develop, import check, run orchestrated example
  - python-wheel: maturin build --release, upload wheel artifacts

13) Troubleshooting
- PyO3 link errors on macOS: ensure Xcode CLT, and that build.rs in FFI adds extension link args automatically
- maturin develop requires virtualenv: create `.venv` and activate before running
- Python version mismatch: ensure Python 3.9.x; ABI3 cp39 is expected
- Cargo caches stale: `cargo clean` then rebuild
- Decimal parse errors: verify Money.value strings (e.g., "10.00")

14) Contribution guidelines
- See [CONTRIBUTING.md](CONTRIBUTING.md)
- Before PRs: `cargo fmt`, `cargo clippy -D warnings`, `cargo test --workspace`, `maturin develop` and run examples

15) Licensing and compliance
- Proprietary; enterprise features gated by license env variables
- Security/licensing notes: [docs/SECURITY_LICENSE.md](docs/SECURITY_LICENSE.md)

16) Links and internal references
- Architecture: [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)
- Metering: [docs/METERING.md](docs/METERING.md)
- Settlement: [docs/SETTLEMENT.md](docs/SETTLEMENT.md)
- FFI/Python: [docs/FFI_PYTHON.md](docs/FFI_PYTHON.md)
- Build: [docs/BUILD.md](docs/BUILD.md)
- CI/CD: [docs/CI_CD.md](docs/CI_CD.md)
- Changelog: [CHANGELOG.md](CHANGELOG.md)
- Contributing: [CONTRIBUTING.md](CONTRIBUTING.md)

Internal resources (update with org links):
- Architecture deep-dive (Confluence): <update-link>
- Runbook / On-call rotation: <update-link>
- Team channel (Slack): #hypercore
