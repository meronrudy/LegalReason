use crate::{dto::*, errors::*};
use chrono::Utc;
use rust_decimal::prelude::*;
use rust_decimal::Decimal;
use sha2::{Digest, Sha256};

#[derive(Debug, Default)]
pub struct Ledger {
    entries: Vec<LedgerEntry>,
}

fn sha256_hex(s: &str) -> String {
    let mut h = Sha256::new();
    h.update(s.as_bytes());
    hex::encode(h.finalize())
}

pub fn canonicalize_intent(intent: &ValueFlowIntent) -> SettlementResult<String> {
    // Deterministic canonical JSON: use serde_json then sort keys by using Value->String via to_string on a Value built from intent.
    // For stricter canonicalization, implement RFC 8785 later.
    let v = serde_json::to_value(intent).map_err(|e| SettlementError::Internal(e.to_string()))?;
    Ok(v.to_string())
}

pub fn create_value_flow(intent: ValueFlowIntent) -> SettlementResult<ValueFlow> {
    // validate shares
    let sum: u32 = intent.contributors.iter().map(|c| c.share_bps).sum();
    if sum != 10_000 {
        return Err(SettlementError::Validation(format!(
            "contributors share_bps must sum to 10000, got {}",
            sum
        )));
    }
    let canonical_json = canonicalize_intent(&intent)?;
    let value_flow_id = sha256_hex(&canonical_json);
    Ok(ValueFlow { value_flow_id, intent, canonical_json })
}

impl Ledger {
    pub fn new() -> Self {
        Self::default()
    }

    /// Post double-entry entries splitting amount by shares.
    /// Accounts are conceptual strings; in production, map to internal account IDs.
    pub fn post(&mut self, vf: &ValueFlow) -> SettlementResult<PostReceipt> {
        let ts = Utc::now().to_rfc3339();
        let mut entries = Vec::new();

        // Split amount by contributor shares (basis points) with deterministic rounding
        let currency = vf.intent.amount.currency.clone();
        let total = parse_decimal(&vf.intent.amount.value)?;
        let scale = dp_for_currency(&currency);

        let mut allocated_sum = Decimal::ZERO;
        let contributor_count = vf.intent.contributors.len();

        for (idx, c) in vf.intent.contributors.iter().enumerate() {
            let entry_payload = format!("{}:{}:{}:{}", vf.value_flow_id, c.did, c.share_bps, c.destination);
            let metadata_hash = sha256_hex(&entry_payload);
            let entry_id = sha256_hex(&format!("{}:{}", ts, entry_payload));

            // Compute share amount
            let mut share_amount = if idx + 1 == contributor_count {
                // Last contributor gets the residual to ensure exact conservation
                (total - allocated_sum).round_dp_with_strategy(scale, RoundingStrategy::MidpointNearestEven)
            } else {
                let ratio = Decimal::from(c.share_bps) / Decimal::from(10_000u32);
                let amt = (total * ratio).round_dp_with_strategy(scale, RoundingStrategy::MidpointNearestEven);
                allocated_sum += amt;
                amt
            };

            // Guard against negative zero representations
            if share_amount.is_sign_negative() && share_amount.is_zero() {
                share_amount = Decimal::ZERO;
            }

            entries.push(LedgerEntry {
                entry_id,
                ts: ts.clone(),
                debit_account: vf.intent.account_id.clone(),
                credit_account: c.destination.clone(),
                amount: Money { currency: currency.clone(), value: share_amount.normalize().to_string() },
                value_flow_id: vf.value_flow_id.clone(),
                metadata_hash,
            });
        }

        // append-only
        self.entries.extend(entries.clone());

        Ok(PostReceipt {
            value_flow_id: vf.value_flow_id.clone(),
            entries,
        })
    }

    pub fn entries(&self) -> &[LedgerEntry] {
        &self.entries
    }
}

fn parse_decimal(s: &str) -> SettlementResult<Decimal> {
    Decimal::from_str_exact(s).map_err(|e| SettlementError::Validation(format!("invalid decimal '{}': {}", s, e)))
}

fn dp_for_currency(ccy: &str) -> u32 {
    match ccy {
        // Common fiat
        "USD" | "EUR" | "GBP" | "CAD" | "AUD" | "NZD" | "SGD" | "JPY" => 2,
        // Crypto examples with more precision could be added; default to 8 for safety
        "BTC" | "ETH" | "USDC" | "USDT" => 8,
        _ => 2,
    }
}
