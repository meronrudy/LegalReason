# Hypercore Settlement System

## Overview

The Hypercore Settlement System provides a secure, auditable mechanism for tracking value flows, netting positions, and generating cryptographic proofs for settlement verification. This document describes the settlement architecture, data models, and verification procedures.

## Core Components

### Value Flow

A value flow represents a transfer of value with multiple contributors:

```rust
ValueFlow {
    value_flow_id: String,      // Unique identifier (hash of canonical JSON)
    intent: ValueFlowIntent,    // Intent details
    canonical_json: String,     // Canonical JSON representation
}
```

The `ValueFlowIntent` contains:
- `account_id`: Source account
- `contributors`: List of recipients with share allocations
- `amount`: Total value being transferred
- `provenance_id`: Optional link to provenance data
- `created_at`: Timestamp (ISO-8601)

### Ledger

The ledger maintains an append-only record of all value transfers:

```rust
Ledger {
    entries: Vec<LedgerEntry>,  // Append-only ledger entries
}
```

Each `LedgerEntry` contains:
- `entry_id`: Unique identifier
- `ts`: Timestamp (RFC3339)
- `debit_account`: Source account
- `credit_account`: Destination account
- `amount`: Value transferred
- `value_flow_id`: Reference to originating value flow
- `metadata_hash`: Hash of entry metadata

### Netting

The netting system aggregates ledger entries within time windows:

```rust
WindowSpec {
    window_id: String,  // Unique window identifier
    start: String,      // Start time (RFC3339)
    end: String,        // End time (RFC3339)
}
```

Netting produces a list of `NetPosition` objects:
- `counterparty`: Account identifier
- `amount`: Aggregated value

### Settlement Batch

A settlement batch combines net positions with a merkle root:

```rust
SettlementBatch {
    window: WindowSpec,
    net_positions: Vec<NetPosition>,
    merkle_root: String,  // Hex-encoded merkle root
}
```

### Merkle Proofs

Merkle proofs enable verification of individual positions:

```rust
MerkleProof {
    value_flow_id: String,
    leaf_hash: String,
    siblings: Vec<String>,
    index: usize,
    root: String,
}
```

## Settlement Process

1. **Value Flow Creation**:
   ```rust
   let intent = ValueFlowIntent { /* ... */ };
   let value_flow = create_value_flow(intent)?;
   ```

2. **Ledger Posting**:
   ```rust
   let mut ledger = Ledger::new();
   let receipt = ledger.post(&value_flow)?;
   ```

3. **Position Netting**:
   ```rust
   let window = WindowSpec { /* ... */ };
   let positions = net_positions(&window, ledger.entries())?;
   ```

4. **Batch Creation and Proof Generation**:
   ```rust
   let (root, leaves) = batch_and_proof(&window, &positions)?;
   let proof = make_proof(&window, &positions, index)?;
   ```

## Verification Procedure

To verify a merkle proof:

1. **Compute Leaf Hash**:
   ```rust
   let leaf = leaf_hash(
       &proof.value_flow_id,
       &position.counterparty,
       &position.amount.currency,
       &position.amount.value,
       &window.window_id
   );
   ```

2. **Convert Hex Strings to Byte Arrays**:
   ```rust
   let root_bytes = hex::decode(&proof.root)?;
   let mut root_array = [0u8; 32];
   root_array.copy_from_slice(&root_bytes);
   
   let siblings: Vec<[u8; 32]> = proof.siblings.iter()
       .map(|s| {
           let bytes = hex::decode(s)?;
           let mut array = [0u8; 32];
           array.copy_from_slice(&bytes);
           Ok(array)
       })
       .collect::<Result<_, _>>()?;
   ```

3. **Verify the Proof**:
   ```rust
   let is_valid = verify(root_array, leaf, &siblings, proof.index);
   ```

## Time Window Filtering

The settlement system supports time-based filtering of ledger entries:

1. Parse window timestamps (RFC3339)
2. Filter entries with timestamps in the range [start, end)
3. Aggregate amounts by (counterparty, currency)
4. Return sorted positions

Example:
```rust
let window = WindowSpec {
    window_id: "weekly-2025-01",
    start: "2025-01-01T00:00:00Z",
    end: "2025-01-08T00:00:00Z",
};
let positions = net_positions(&window, ledger.entries())?;
```

## Security Considerations

- All hashes use SHA-256 for cryptographic security
- Timestamps use RFC3339 format for precision and standardization
- Decimal values use string representation to avoid floating-point issues
- Merkle trees provide cryptographic verification of settlement data
- Canonical JSON ensures deterministic serialization

## Integration with External Systems

The settlement system can integrate with:
- Payment processors
- Accounting systems
- Blockchain networks
- Regulatory reporting systems

## Performance Characteristics

- Ledger operations are O(n) where n is the number of contributors
- Netting operations are O(m) where m is the number of ledger entries
- Merkle proof generation is O(log p) where p is the number of positions
- Verification is O(log p) for a single position