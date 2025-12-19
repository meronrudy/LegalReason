use engine_core::*;

#[test]
fn freeze_and_reasoning_smoke() {
    let mut g = DynamicGraph::new();
    let a = g.add_node(NodeType::Fact, serde_json::json!({"fact":"A"}), None, None);
    let b = g.add_node(NodeType::Fact, serde_json::json!({"fact":"B"}), None, None);
    let c = g.add_node(NodeType::Rule, serde_json::json!({"rule":"A and B -> C"}), None, None);

    // Create a meter to track operations
    let mut m = Meter::new();
    
    g.add_hyperedge(
        HyperedgeType::RuleEdge{strength:None, jurisdiction:None, temporal:None},
        vec![a,b],
        c,
        serde_json::json!({"kind":"implication"}),
        None,
        Some(&mut m)
    ).unwrap();

    let fg = g.freeze();
    let input = ReasoningInput{
        claim: serde_json::json!({"ask":"C"}),
        options: ReasoningOptions{jurisdiction:Some("US".into()), as_of_valid_time:None, as_of_tx_time:None, max_steps:Some(10)}
    };
    
    let res = run_reasoning(&fg, &input, &mut m).unwrap();
    
    // Verify reasoning results
    assert!(!res.conclusions.is_empty());
    assert!(res.provenance_bundle_id.is_some());
    
    // Verify meter has required keys
    assert!(m.validate_required_keys());
    
    // Check meter snapshot
    let snap = m.snapshot();
    assert!(snap.get("counters").is_some());
    assert!(snap.get("timers_ms").is_some());
    
    // Verify stripe meters
    let stripe_meters = m.to_stripe_meters();
    assert!(!stripe_meters.is_empty());
    
    // Check that at least one meter has a unit other than "unit"
    assert!(stripe_meters.iter().any(|m| m.unit != "unit"));
}

#[test]
fn freeze_thaw_roundtrip() {
    // Create a dynamic graph
    let mut g = DynamicGraph::new();
    let a = g.add_node(NodeType::Fact, serde_json::json!({"fact":"A"}), None, None);
    let b = g.add_node(NodeType::Fact, serde_json::json!({"fact":"B"}), None, None);
    let c = g.add_node(NodeType::Rule, serde_json::json!({"rule":"A and B -> C"}), None, None);

    g.add_hyperedge(
        HyperedgeType::RuleEdge{strength:None, jurisdiction:None, temporal:None},
        vec![a,b],
        c,
        serde_json::json!({"kind":"implication"}),
        None,
        None
    ).unwrap();

    // Freeze the graph
    let fg = g.freeze();
    
    // Check that adjacency structures are populated
    assert!(!fg.node_to_incoming_edges.is_empty());
    assert!(!fg.node_to_outgoing_edges.is_empty());
    
    // Test neighbors query
    let neighbors = fg.neighbors(a);
    assert!(!neighbors.is_empty());
    assert!(neighbors.contains(&c));
    
    // Thaw the graph back to dynamic
    let g2 = fg.thaw().unwrap();
    
    // Check that node and edge counts are preserved
    assert_eq!(g2.node_count(), fg.node_count());
    assert_eq!(g2.edge_count(), fg.edge_count());
    
    // Freeze again and verify structure is identical
    let fg2 = g2.freeze();
    assert_eq!(fg2.node_count(), fg.node_count());
    assert_eq!(fg2.edge_count(), fg.edge_count());
    
    // Verify neighbors are the same
    let neighbors2 = fg2.neighbors(a);
    assert_eq!(neighbors, neighbors2);
}

#[test]
fn provenance_bundle_id_generation() {
    // Create a provenance bundle
    let mut bundle = ProvBundle::new();
    
    // Add some test data
    bundle.add_entity(
        "entity1".to_string(),
        serde_json::json!({"type": "test", "value": "data"})
    );
    
    bundle.add_activity(
        "activity1".to_string(),
        serde_json::json!({"type": "test", "timestamp": "2023-01-01T00:00:00Z"})
    );
    
    bundle.add_agent(
        "agent1".to_string(),
        serde_json::json!({"type": "software", "name": "test"})
    );
    
    bundle.add_relation(
        serde_json::json!({
            "type": "wasGeneratedBy",
            "entity": "entity1",
            "activity": "activity1"
        })
    );
    
    // Compute bundle ID
    let bundle_id = bundle.compute_bundle_id().unwrap();
    
    // Verify it's a valid hex string of the right length (SHA-256 = 64 hex chars)
    assert_eq!(bundle_id.len(), 64);
    assert!(bundle_id.chars().all(|c| c.is_ascii_hexdigit()));
    
    // Compute again and verify determinism
    let bundle_id2 = bundle.compute_bundle_id().unwrap();
    assert_eq!(bundle_id, bundle_id2);
}

#[test]
fn license_check_smoke() {
    // This should always succeed in the default configuration
    let result = check_license();
    assert!(result.is_ok());
}
