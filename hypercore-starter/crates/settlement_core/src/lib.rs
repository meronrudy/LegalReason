//! settlement_core primitives.
//! - ValueFlow intent canonicalization and ID (sha256 over canonical JSON)
//! - Double-entry ledger posting with contributor share splits
//! - Windowed netting by RFC3339 time intervals
//! - Merkle root and inclusion proof generation/verification
//! Public surfaces: `Ledger`, `net_positions`, `merkle_root`, `prove`, `verify`.

pub mod dto;
pub mod errors;
pub mod ledger;
pub mod merkle;
pub mod netting;

pub use dto::*;
pub use errors::*;
pub use ledger::*;
pub use merkle::*;
pub use netting::*;
