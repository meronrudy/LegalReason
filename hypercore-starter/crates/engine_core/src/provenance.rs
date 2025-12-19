use crate::errors::*;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tracing::{debug, instrument};

/// Minimal PROV-like structures. Expand as needed.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProvEntity {
    pub id: String,
    pub attrs: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProvActivity {
    pub id: String,
    pub attrs: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProvAgent {
    pub id: String,
    pub attrs: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProvBundle {
    pub entities: Vec<ProvEntity>,
    pub activities: Vec<ProvActivity>,
    pub agents: Vec<ProvAgent>,
    pub relations: Vec<serde_json::Value>,
}

impl ProvBundle {
    /// Create a new empty provenance bundle
    pub fn new() -> Self {
        Self {
            entities: Vec::new(),
            activities: Vec::new(),
            agents: Vec::new(),
            relations: Vec::new(),
        }
    }
    
    /// Add an entity to the bundle
    pub fn add_entity(&mut self, id: String, attrs: serde_json::Value) {
        self.entities.push(ProvEntity { id, attrs });
    }
    
    /// Add an activity to the bundle
    pub fn add_activity(&mut self, id: String, attrs: serde_json::Value) {
        self.activities.push(ProvActivity { id, attrs });
    }
    
    /// Add an agent to the bundle
    pub fn add_agent(&mut self, id: String, attrs: serde_json::Value) {
        self.agents.push(ProvAgent { id, attrs });
    }
    
    /// Add a relation to the bundle
    pub fn add_relation(&mut self, relation: serde_json::Value) {
        self.relations.push(relation);
    }
    
    /// Compute a deterministic bundle_id as sha256(canonical_json(bundle))
    #[instrument(level = "debug", skip_all)]
    pub fn compute_bundle_id(&self) -> EngineResult<String> {
        debug!("Computing bundle ID");
        
        // Serialize to canonical JSON (sorted keys)
        let json = serde_json::to_string(self)
            .map_err(|e| EngineError::Internal(format!("Failed to serialize bundle: {}", e)))?;
        
        // Compute SHA-256 hash
        let mut hasher = Sha256::new();
        hasher.update(json.as_bytes());
        let hash = hasher.finalize();
        
        // Convert to hex string
        let bundle_id = hex::encode(hash);
        debug!(bundle_id, "Computed bundle ID");
        
        Ok(bundle_id)
    }
}

impl Default for ProvBundle {
    fn default() -> Self {
        Self::new()
    }
}
