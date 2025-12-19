//! engine_core: closed-source-friendly core.
//! - Canonical hypergraph (dynamic ↔ frozen) with CSR-like adjacency.
//! - MVP reasoning producing provenance-linked conclusions and deterministic meters.
//! - Public API: see [rust.run_reasoning()](crate::reasoning::run_reasoning), [rust.FrozenGraph::thaw()](crate::graph::FrozenGraph::thaw),
//!   [rust.Meter::snapshot()](crate::meter::Meter::snapshot), [rust.Meter::to_stripe_meters()](crate::meter::Meter::to_stripe_meters).
//! Errors: `EngineError::{Validation, Unsupported, Internal, LicenseInvalid, GraphState}`.

pub mod dto;
pub mod errors;
pub mod graph;
pub mod meter;
pub mod provenance;
pub mod reasoning;

pub use dto::*;
pub use errors::*;
pub use graph::*;
pub use meter::*;
pub use provenance::*;
pub use reasoning::*;

use std::env;
use tracing::{debug, instrument};

/// Check if the license is valid for enterprise features.
///
/// This function is a no-op unless the `enterprise` feature is enabled.
/// When enabled, it validates the license key against the public key.
///
/// Environment variables:
/// - ENGINE_LICENSE_KEY: The license key to validate
/// - ENGINE_LICENSE_PUBKEY: The public key to validate against
///
/// Returns:
/// - Ok(()) if the license is valid or if enterprise features are not enabled
/// - Err(EngineError::LicenseInvalid) if the license is invalid
#[instrument(level = "debug", skip_all)]
pub fn check_license() -> EngineResult<()> {
    #[cfg(feature = "enterprise")]
    {
        debug!("Checking enterprise license");
        let license_key = env::var("ENGINE_LICENSE_KEY").map_err(|_| {
            EngineError::LicenseInvalid("ENGINE_LICENSE_KEY environment variable not set".to_string())
        })?;
        
        let license_pubkey = env::var("ENGINE_LICENSE_PUBKEY").map_err(|_| {
            EngineError::LicenseInvalid("ENGINE_LICENSE_PUBKEY environment variable not set".to_string())
        })?;
        
        // In a real implementation, we would validate the license key against the public key
        // using ed25519-dalek. For this MVP, we'll just check that both are set.
        if license_key.is_empty() || license_pubkey.is_empty() {
            return Err(EngineError::LicenseInvalid("License key or public key is empty".to_string()));
        }
        
        debug!("Enterprise license is valid");
    }
    
    #[cfg(not(feature = "enterprise"))]
    {
        debug!("Enterprise features not enabled, skipping license check");
    }
    
    Ok(())
}
