use crate::{dto::*, errors::*};
use chrono::{DateTime, ParseError};
use rust_decimal::Decimal;
use rust_decimal::prelude::*;
use std::collections::BTreeMap;

/// Netting with time window filtering:
/// Aggregate total amounts per credit_account for the given window.
/// Filters entries by timestamp within [start, end) range.
pub fn net_positions(window: &WindowSpec, entries: &[LedgerEntry]) -> SettlementResult<Vec<NetPosition>> {
    // Parse window timestamps
    let start = parse_rfc3339(&window.start)?;
    let end = parse_rfc3339(&window.end)?;
    
    // Sum amounts per (counterparty, currency), filtering by time window
    let mut map: BTreeMap<(String, String), Decimal> = BTreeMap::new();
    for e in entries {
        // Parse entry timestamp
        let entry_ts = parse_rfc3339(&e.ts)?;
        
        // Skip entries outside the window [start, end)
        if entry_ts < start || entry_ts >= end {
            continue;
        }
        
        let key = (e.credit_account.clone(), e.amount.currency.clone());
        let dec = Decimal::from_str_exact(&e.amount.value)
            .map_err(|er| SettlementError::Validation(format!("invalid decimal '{}': {}", e.amount.value, er)))?;
        *map.entry(key).or_insert(Decimal::ZERO) += dec;
    }
    
    // Return sorted positions (BTreeMap preserves order)
    Ok(map
        .into_iter()
        .map(|((counterparty, currency), dec)| NetPosition {
            counterparty,
            amount: Money { currency, value: dec.normalize().to_string() },
        })
        .collect())
}

/// Parse RFC3339 timestamp string
fn parse_rfc3339(ts: &str) -> SettlementResult<DateTime<chrono::Utc>> {
    DateTime::parse_from_rfc3339(ts)
        .map(|dt| dt.with_timezone(&chrono::Utc))
        .map_err(|e: ParseError| SettlementError::Validation(format!("invalid timestamp '{}': {}", ts, e)))
}
