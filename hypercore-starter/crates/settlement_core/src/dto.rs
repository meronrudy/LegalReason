use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Money {
    pub currency: String,
    pub value: String, // decimal as string to avoid float issues
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Contributor {
    pub did: String,
    pub share_bps: u32, // basis points (0..=10000)
    pub destination: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValueFlowIntent {
    pub account_id: String,
    pub request_id: String,
    pub contributors: Vec<Contributor>,
    pub amount: Money,
    pub provenance_id: Option<String>,
    pub memo: Option<String>,
    pub created_at: Option<String>, // ISO-8601
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValueFlow {
    pub value_flow_id: String,
    pub intent: ValueFlowIntent,
    pub canonical_json: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LedgerEntry {
    pub entry_id: String,
    pub ts: String,
    pub debit_account: String,
    pub credit_account: String,
    pub amount: Money,
    pub value_flow_id: String,
    pub metadata_hash: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PostReceipt {
    pub value_flow_id: String,
    pub entries: Vec<LedgerEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WindowSpec {
    pub window_id: String,
    pub start: String,
    pub end: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetPosition {
    pub counterparty: String,
    pub amount: Money,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SettlementBatch {
    pub window: WindowSpec,
    pub net_positions: Vec<NetPosition>,
    pub merkle_root: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MerkleProof {
    pub value_flow_id: String,
    pub leaf_hash: String,
    pub siblings: Vec<String>,
    pub index: usize,
    pub root: String,
}
