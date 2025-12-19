# Hypercore Python FFI Interface

## Overview

The Hypercore Python FFI (Foreign Function Interface) provides Python bindings to the Rust core libraries. This document describes the architecture, usage patterns, and build process for the Python interface.

## Architecture

The FFI layer consists of three main components:

1. **Rust FFI Layer** (`engine_ffi` crate): Provides C-compatible functions that wrap the Rust core functionality
2. **Python Bindings** (`hypercore_sdk` package): Python wrapper classes that provide a Pythonic interface
3. **Build System** (Maturin): Handles compilation and packaging of the Rust code into Python wheels

### Rust FFI Layer

The Rust FFI layer uses the `ffi-support` crate to handle memory management and error handling between Rust and Python. Key components include:

- **FFI-safe types**: Serializable structs that can be passed across the language boundary
- **Error handling**: Consistent error propagation from Rust to Python
- **Memory management**: Safe handling of resources between languages

### Python Bindings

The Python bindings provide a high-level, Pythonic API that wraps the low-level FFI functions:

- **Session**: Manages the lifecycle of a reasoning session
- **Orchestrator**: Coordinates complex workflows
- **Error handling**: Converts Rust errors to Python exceptions

## Usage

### Basic Usage

```python
from hypercore_sdk import Session

# Create a session
session = Session()

# Add facts and rules
session.add_fact({"fact": "A"})
session.add_fact({"fact": "B"})
session.add_rule({"rule": "A and B -> C"})

# Run reasoning
result = session.reason({"ask": "C"})

# Access results
for conclusion in result.conclusions:
    print(conclusion)

# Access provenance
provenance_id = result.provenance_bundle_id
```

### Orchestration

```python
from hypercore_sdk import Orchestrator

# Create an orchestrator
orchestrator = Orchestrator()

# Configure the workflow
orchestrator.add_reasoning_step("step1", {"ask": "X"})
orchestrator.add_reasoning_step("step2", {"ask": "Y"}, depends_on=["step1"])

# Run the workflow
results = orchestrator.execute()

# Access results by step
step1_result = results["step1"]
step2_result = results["step2"]
```

### Settlement Operations

```python
from hypercore_sdk import ValueFlow, Ledger

# Create a value flow
value_flow = ValueFlow.create(
    account_id="account1",
    contributors=[
        {"did": "did1", "share_bps": 5000, "destination": "dest1"},
        {"did": "did2", "share_bps": 5000, "destination": "dest2"},
    ],
    amount={"currency": "USD", "value": "100.00"},
)

# Post to ledger
ledger = Ledger()
receipt = ledger.post(value_flow)

# Net positions
positions = ledger.net_positions(
    window_id="window1",
    start="2025-01-01T00:00:00Z",
    end="2025-01-02T00:00:00Z",
)
```

## Memory Management

The FFI layer handles memory management to prevent leaks:

1. Rust objects are wrapped in opaque handles
2. Python objects hold references to these handles
3. When Python objects are garbage collected, the Rust resources are freed
4. Explicit `close()` methods are provided for immediate resource release

## Error Handling

Errors are propagated from Rust to Python as exceptions:

1. Rust errors are serialized and passed to Python
2. The Python layer converts these to appropriate exception types
3. Stack traces are preserved where possible

## Thread Safety

The FFI interface is designed to be thread-safe:

- Each session maintains its own state
- Global state is avoided
- Thread-local storage is used where necessary

## Python Version Compatibility

The FFI interface is compatible with Python 3.9+ and is tested with:

- Python 3.9
- Python 3.10
- Python 3.11

## Building Python Wheels

The Python bindings are packaged as wheels using Maturin:

```bash
# Install maturin
pip install maturin

# Build the wheel
maturin build -m crates/engine_ffi/Cargo.toml --release

# Install the wheel
pip install target/wheels/*.whl
```

## API Reference

### Session Class

- `add_node(node_type, data, metadata)`: Add a node to the graph
- `add_edge(edge_type, sources, target, data)`: Add an edge to the graph
- `reason(claim, options)`: Run reasoning on the graph
- `get_meter_snapshot()`: Get the current meter values
- `close()`: Release resources

### Orchestrator Class

- `add_reasoning_step(step_id, claim, options, depends_on)`: Add a reasoning step
- `execute()`: Execute the workflow
- `get_results()`: Get all results
- `get_meter_totals()`: Get aggregated meter values

### ValueFlow Class

- `create(account_id, contributors, amount, metadata)`: Create a value flow
- `get_id()`: Get the value flow ID
- `get_canonical_json()`: Get the canonical JSON representation

### Ledger Class

- `post(value_flow)`: Post a value flow to the ledger
- `get_entries()`: Get all ledger entries
- `net_positions(window_id, start, end)`: Net positions for a time window