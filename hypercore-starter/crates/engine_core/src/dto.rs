use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct NodeId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct HyperedgeId(pub u64);

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeRange {
    pub start: Option<String>, // ISO-8601
    pub end: Option<String>,   // ISO-8601
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bitemporal {
    pub valid_time: TimeRange,
    pub transaction_time: TimeRange,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum NodeType {
    Fact,
    Rule,
    Statute,
    Case,
    Entity,
    Argument,
    Norm,
    Other(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum HyperedgeType {
    RuleEdge {
        strength: Option<f64>,
        jurisdiction: Option<String>,
        temporal: Option<Bitemporal>,
    },
    AttackEdge { kind: String },
    Other(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Node {
    pub id: NodeId,
    pub node_type: NodeType,
    pub payload: serde_json::Value,
    pub temporal: Option<Bitemporal>,
    pub prov_ref: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Hyperedge {
    pub id: HyperedgeId,
    pub edge_type: HyperedgeType,
    pub tail: Vec<NodeId>,
    pub head: NodeId,
    pub payload: serde_json::Value,
    pub prov_ref: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReasoningOptions {
    pub jurisdiction: Option<String>,
    pub as_of_valid_time: Option<String>,
    pub as_of_tx_time: Option<String>,
    pub max_steps: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReasoningInput {
    pub claim: serde_json::Value,
    pub options: ReasoningOptions,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReasoningResult {
    pub conclusions: Vec<serde_json::Value>,
    pub explanation: serde_json::Value,
    pub provenance_bundle_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportedAnalysis {
    pub api_version: String,
    pub analysis_time: String,
    pub result: ReasoningResult,
}
