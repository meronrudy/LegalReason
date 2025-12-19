use crate::{dto::*, errors::*};
use sha2::{Digest, Sha256};

fn h(bytes: &[u8]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hasher.finalize().into()
}

fn hex32(x: [u8; 32]) -> String {
    hex::encode(x)
}

pub fn leaf_hash(value_flow_id: &str, counterparty: &str, currency: &str, value: &str, window_id: &str) -> [u8; 32] {
    let s = format!("{}|{}|{}|{}|{}", value_flow_id, counterparty, currency, value, window_id);
    h(s.as_bytes())
}

pub fn merkle_root(leaves: &[[u8; 32]]) -> [u8; 32] {
    if leaves.is_empty() {
        return h(b"");
    }
    let mut level: Vec<[u8; 32]> = leaves.to_vec();
    while level.len() > 1 {
        let mut next = Vec::with_capacity((level.len() + 1) / 2);
        for pair in level.chunks(2) {
            if pair.len() == 1 {
                next.push(h(&pair[0]));
            } else {
                let mut buf = Vec::with_capacity(64);
                buf.extend_from_slice(&pair[0]);
                buf.extend_from_slice(&pair[1]);
                next.push(h(&buf));
            }
        }
        level = next;
    }
    level[0]
}

pub fn prove(leaves: &[[u8; 32]], index: usize) -> Vec<[u8; 32]> {
    if leaves.is_empty() || index >= leaves.len() {
        return vec![];
    }
    let mut proof = Vec::new();
    let mut idx = index;
    let mut level: Vec<[u8; 32]> = leaves.to_vec();

    while level.len() > 1 {
        let sib = if idx % 2 == 0 { idx + 1 } else { idx - 1 };
        if sib < level.len() {
            proof.push(level[sib]);
        }
        // build next level
        let mut next = Vec::with_capacity((level.len() + 1) / 2);
        for pair in level.chunks(2) {
            if pair.len() == 1 {
                next.push(h(&pair[0]));
            } else {
                let mut buf = Vec::with_capacity(64);
                buf.extend_from_slice(&pair[0]);
                buf.extend_from_slice(&pair[1]);
                next.push(h(&buf));
            }
        }
        idx /= 2;
        level = next;
    }

    proof
}

pub fn verify(root: [u8; 32], leaf: [u8; 32], siblings: &[[u8; 32]], mut index: usize) -> bool {
    let mut cur = leaf;
    for s in siblings {
        let mut buf = Vec::with_capacity(64);
        if index % 2 == 0 {
            buf.extend_from_slice(&cur);
            buf.extend_from_slice(s);
        } else {
            buf.extend_from_slice(s);
            buf.extend_from_slice(&cur);
        }
        cur = h(&buf);
        index /= 2;
    }
    cur == root
}

pub fn batch_and_proof(window: &WindowSpec, net: &[NetPosition]) -> SettlementResult<(String, Vec<[u8; 32]>)> {
    // MVP leaves: (value_flow_id is not available at net position granularity),
    // so we hash (counterparty,currency,value,window_id). Production should include value_flow_id-level leaves.
    let leaves: Vec<[u8; 32]> = net.iter().map(|p| {
        leaf_hash("vf", &p.counterparty, &p.amount.currency, &p.amount.value, &window.window_id)
    }).collect();
    let root = merkle_root(&leaves);
    Ok((hex32(root), leaves))
}

pub fn make_proof(window: &WindowSpec, net: &[NetPosition], index: usize) -> SettlementResult<MerkleProof> {
    let (root_hex, leaves) = batch_and_proof(window, net)?;
    if index >= leaves.len() {
        return Err(SettlementError::Validation("index out of range".to_string()));
    }
    let siblings = prove(&leaves, index);
    Ok(MerkleProof {
        value_flow_id: "vf".to_string(),
        leaf_hash: hex::encode(leaves[index]),
        siblings: siblings.iter().map(|x| hex::encode(x)).collect(),
        index,
        root: root_hex,
    })
}
