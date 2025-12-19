use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use tracing::{debug, instrument};

/// Required meter keys that should always be present in exports
const REQUIRED_METER_KEYS: [&str; 5] = [
    "hg.nodes.touched",
    "hg.edges.touched",
    "hg.support.paths",
    "hg.runtime.ms",
    "hg.statements.node",
];

/// Deterministic per-request meter.
/// Create a new Meter per request/session to avoid cross-talk.
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct Meter {
    counters: BTreeMap<String, u64>,
    timers_ms: BTreeMap<String, u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StripeMeterLine {
    pub key: String,
    pub quantity: u64,
    pub unit: String,
}

impl Meter {
    /// Create a new meter with default values for required keys
    pub fn new() -> Self {
        let mut meter = Self::default();
        // Initialize required counters to 0
        for key in REQUIRED_METER_KEYS.iter() {
            if key.ends_with(".ms") {
                meter.timers_ms.insert(key.to_string(), 0);
            } else {
                meter.counters.insert(key.to_string(), 0);
            }
        }
        meter
    }

    #[instrument(level = "debug", skip_all)]
    pub fn inc(&mut self, key: &str, by: u64) {
        debug!(%key, %by, "Incrementing meter");
        *self.counters.entry(key.to_string()).or_insert(0) += by;
    }

    #[instrument(level = "debug", skip_all)]
    pub fn set_timer_ms(&mut self, key: &str, ms: u64) {
        debug!(%key, %ms, "Setting timer");
        self.timers_ms.insert(key.to_string(), ms);
    }

    /// Get a deterministic snapshot of the meter
    /// Returns a JSON object with counters and timers in stable order
    #[instrument(level = "debug", skip_all)]
    pub fn snapshot(&self) -> serde_json::Value {
        debug!("Creating meter snapshot");
        // Ensure all required keys are present
        let mut counters = self.counters.clone();
        let mut timers_ms = self.timers_ms.clone();
        
        for key in REQUIRED_METER_KEYS.iter() {
            if key.ends_with(".ms") {
                timers_ms.entry(key.to_string()).or_insert(0);
            } else {
                counters.entry(key.to_string()).or_insert(0);
            }
        }
        
        serde_json::json!({
            "counters": counters,
            "timers_ms": timers_ms,
        })
    }

    /// Map internal counters to Stripe meters.
    /// Keep this mapping stable and versioned.
    #[instrument(level = "debug", skip_all)]
    pub fn to_stripe_meters(&self) -> Vec<StripeMeterLine> {
        debug!("Converting to stripe meters");
        let mut out = Vec::new();
        
        // Define unit mappings for specific keys
        let mut unit_mappings = BTreeMap::new();
        unit_mappings.insert("hg.nodes.touched", "node");
        unit_mappings.insert("hg.edges.touched", "edge");
        unit_mappings.insert("hg.support.paths", "path");
        unit_mappings.insert("hg.statements.node", "statement");
        unit_mappings.insert("hg.statements.edge", "statement");
        
        // Process counters in deterministic order
        let mut keys: Vec<_> = self.counters.keys().collect();
        keys.sort();
        
        for k in keys {
            let v = self.counters.get(k).unwrap();
            let unit = unit_mappings.get(k.as_str()).unwrap_or(&"unit").to_string();
            
            out.push(StripeMeterLine {
                key: k.clone(),
                quantity: *v,
                unit,
            });
        }
        
        // Process timers in deterministic order
        let mut timer_keys: Vec<_> = self.timers_ms.keys().collect();
        timer_keys.sort();
        
        for k in timer_keys {
            let v = self.timers_ms.get(k).unwrap();
            out.push(StripeMeterLine {
                key: k.clone(),
                quantity: *v,
                unit: "ms".to_string(),
            });
        }
        
        out
    }
    
    /// Check if all required meter keys are present
    pub fn validate_required_keys(&self) -> bool {
        let mut missing_keys = HashSet::new();
        
        for key in REQUIRED_METER_KEYS.iter() {
            if key.ends_with(".ms") {
                if !self.timers_ms.contains_key(*key) {
                    missing_keys.insert(*key);
                }
            } else if !self.counters.contains_key(*key) {
                missing_keys.insert(*key);
            }
        }
        
        if !missing_keys.is_empty() {
            debug!(?missing_keys, "Missing required meter keys");
            return false;
        }
        
        true
    }
}
