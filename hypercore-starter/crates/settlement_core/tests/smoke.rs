use settlement_core::*;

#[test]
fn value_flow_and_ledger_smoke() {
    let intent = ValueFlowIntent{
        account_id: "acct".into(),
        request_id: "req".into(),
        contributors: vec![
            Contributor{did:"did:ex:a".into(), share_bps:7000, destination:"dest_a".into()},
            Contributor{did:"did:ex:b".into(), share_bps:3000, destination:"dest_b".into()},
        ],
        amount: Money{currency:"USD".into(), value:"10.00".into()},
        provenance_id: None,
        memo: None,
        created_at: None,
    };
    let vf = create_value_flow(intent).unwrap();
    let mut ledger = Ledger::new();
    let receipt = ledger.post(&vf).unwrap();
    assert_eq!(receipt.value_flow_id, vf.value_flow_id);
    assert_eq!(ledger.entries().len(), 2);
}
