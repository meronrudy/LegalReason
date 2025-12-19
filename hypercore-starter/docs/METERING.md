# Hypercore Metering System

## Overview

The Hypercore metering system provides deterministic tracking of computational resources used during reasoning operations. This document describes the metering architecture, key metrics, and integration with billing systems like Stripe.

## Metering Architecture

The metering system is built around the `Meter` struct in the engine_core crate. Key features include:

- Deterministic counters and timers
- Required meter keys for consistent reporting
- Conversion to Stripe-compatible billing units
- Thread-safe operation for concurrent usage

## Key Metrics

### Required Meter Keys

The following meter keys are required and always present in meter exports:

| Meter Key | Description | Unit | Stripe Mapping |
|-----------|-------------|------|---------------|
| `hg.nodes.touched` | Number of graph nodes accessed during reasoning | node | Billable node operations |
| `hg.edges.touched` | Number of hyperedges traversed during reasoning | edge | Billable edge operations |
| `hg.support.paths` | Number of support paths generated | path | Billable path operations |
| `hg.runtime.ms` | Total runtime in milliseconds | ms | Time-based billing |
| `hg.statements.node` | Number of node statements processed | statement | Billable statement operations |

### Additional Metrics

The system can track additional metrics beyond the required keys:

| Meter Key | Description | Unit |
|-----------|-------------|------|
| `hg.cache.hits` | Number of cache hits during reasoning | unit |
| `hg.cache.misses` | Number of cache misses during reasoning | unit |
| `hg.statements.edge` | Number of edge statements processed | statement |

## Usage Patterns

### Per-Request Metering

Create a new meter for each reasoning request:

```rust
let mut meter = Meter::new();
let result = run_reasoning(&frozen_graph, &input, &mut meter);
let snapshot = meter.snapshot();
```

### Stripe Integration

Meter values can be converted to Stripe-compatible billing units:

```rust
let stripe_meters = meter.to_stripe_meters();
for meter_line in stripe_meters {
    // Send to Stripe: meter_line.key, meter_line.quantity, meter_line.unit
}
```

## Determinism Guarantees

The metering system provides the following determinism guarantees:

1. **Reproducibility**: The same reasoning operation will produce the same meter values
2. **Ordering**: Meter keys are reported in a consistent order (using BTreeMap)
3. **Completeness**: All required keys are always present
4. **Unit Consistency**: Units are consistently applied across meter exports

## Performance Considerations

- Metering adds minimal overhead to reasoning operations
- Counters use efficient integer operations
- Timers use high-resolution system time when available

## Extending the Metering System

To add new meter keys:

1. Use the `inc()` method for counters
2. Use the `set_timer_ms()` method for timers
3. Update the `to_stripe_meters()` method if custom units are needed

## Billing Integration

The metering system is designed to integrate with usage-based billing systems:

1. Collect meter values after operations
2. Convert to appropriate billing units
3. Submit to billing system (e.g., Stripe)

Example mapping to Stripe:

```
hg.nodes.touched (50) → 50 "node" operations
hg.edges.touched (120) → 120 "edge" operations
hg.support.paths (35) → 35 "path" operations
```

## Validation

The `validate_required_keys()` method ensures all required keys are present in the meter. This should be called before exporting meter values to billing systems.