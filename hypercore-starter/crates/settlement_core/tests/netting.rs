use settlement_core::{
    dto::*,
    ledger::{create_value_flow, Ledger},
    netting::net_positions,
};
use chrono::{DateTime, Duration, Utc};

#[test]
fn test_windowed_netting() {
    // Create a ledger
    let mut ledger = Ledger::new();
    
    // Create two value flows with different timestamps
    let vf1 = create_test_value_flow("account1", "USD", "100.00", vec![
        ("did1", 5000, "dest1"),
        ("did2", 5000, "dest2"),
    ]).unwrap();
    
    let vf2 = create_test_value_flow("account2", "USD", "200.00", vec![
        ("did3", 3000, "dest1"), // Same destination as vf1
        ("did4", 7000, "dest3"),
    ]).unwrap();
    
    // Post the value flows to the ledger
    let receipt1 = ledger.post(&vf1).unwrap();
    let receipt2 = ledger.post(&vf2).unwrap();
    
    // Create a clone of the entries with manually adjusted timestamps
    let mut entries = ledger.entries().to_vec();
    
    // Parse the base timestamp from the first entry
    let base_ts = DateTime::parse_from_rfc3339(&entries[0].ts).unwrap();
    let base_utc = base_ts.with_timezone(&Utc);
    
    // Adjust timestamps for testing window filtering
    // First two entries (from vf1) at base time
    // Last two entries (from vf2) at base time + 1 hour
    for i in 2..4 {
        let new_ts = (base_utc + Duration::hours(1)).to_rfc3339();
        entries[i].ts = new_ts;
    }
    
    // Test case 1: Window includes all entries
    let window_all = WindowSpec {
        window_id: "window1".to_string(),
        start: base_utc.to_rfc3339(),
        end: (base_utc + Duration::hours(2)).to_rfc3339(),
    };
    
    let positions_all = net_positions(&window_all, &entries).unwrap();
    
    // Verify all entries are included
    assert_eq!(positions_all.len(), 3); // dest1, dest2, dest3
    
    // Find dest1 position which should have contributions from both value flows
    let dest1_pos = positions_all.iter().find(|p| p.counterparty == "dest1").unwrap();
    assert_eq!(dest1_pos.amount.currency, "USD");
    assert_eq!(dest1_pos.amount.value, "110.00"); // 50.00 from vf1 + 60.00 from vf2
    
    // Test case 2: Window includes only first value flow
    let window_first = WindowSpec {
        window_id: "window2".to_string(),
        start: base_utc.to_rfc3339(),
        end: (base_utc + Duration::minutes(30)).to_rfc3339(),
    };
    
    let positions_first = net_positions(&window_first, &entries).unwrap();
    
    // Verify only first value flow entries are included
    assert_eq!(positions_first.len(), 2); // dest1, dest2
    
    // Find dest1 position which should only have contribution from first value flow
    let dest1_pos_first = positions_first.iter().find(|p| p.counterparty == "dest1").unwrap();
    assert_eq!(dest1_pos_first.amount.currency, "USD");
    assert_eq!(dest1_pos_first.amount.value, "50.00"); // Only from vf1
    
    // Test case 3: Window includes only second value flow
    let window_second = WindowSpec {
        window_id: "window3".to_string(),
        start: (base_utc + Duration::minutes(30)).to_rfc3339(),
        end: (base_utc + Duration::hours(2)).to_rfc3339(),
    };
    
    let positions_second = net_positions(&window_second, &entries).unwrap();
    
    // Verify only second value flow entries are included
    assert_eq!(positions_second.len(), 2); // dest1, dest3
    
    // Find dest1 position which should only have contribution from second value flow
    let dest1_pos_second = positions_second.iter().find(|p| p.counterparty == "dest1").unwrap();
    assert_eq!(dest1_pos_second.amount.currency, "USD");
    assert_eq!(dest1_pos_second.amount.value, "60.00"); // Only from vf2
    
    // Test case 4: Empty window (no entries in range)
    let window_empty = WindowSpec {
        window_id: "window4".to_string(),
        start: (base_utc + Duration::hours(2)).to_rfc3339(),
        end: (base_utc + Duration::hours(3)).to_rfc3339(),
    };
    
    let positions_empty = net_positions(&window_empty, &entries).unwrap();
    assert_eq!(positions_empty.len(), 0);
}

// Helper function to create test value flows
fn create_test_value_flow(
    account_id: &str,
    currency: &str,
    value: &str,
    contributors: Vec<(&str, u32, &str)>,
) -> Result<ValueFlow, settlement_core::errors::SettlementError> {
    let contributors = contributors
        .into_iter()
        .map(|(did, share_bps, destination)| Contributor {
            did: did.to_string(),
            share_bps,
            destination: destination.to_string(),
        })
        .collect();

    let intent = ValueFlowIntent {
        account_id: account_id.to_string(),
        request_id: format!("req-{}", account_id),
        contributors,
        amount: Money {
            currency: currency.to_string(),
            value: value.to_string(),
        },
        provenance_id: None,
        memo: None,
        created_at: Some(Utc::now().to_rfc3339()),
    };

    create_value_flow(intent)
}