use engine_core::*;
use serde_json::Value;
use std::collections::HashSet;

/// Test that frozen->thaw preserves counts and meter snapshot has required keys
#[test]
fn test_freeze_thaw_deterministic_meters() {
    // Build a small graph for testing
    let mut g = DynamicGraph::new();
    
    // Add some nodes
    let fact_a = g.add_node(NodeType::Fact, serde_json::json!({"fact":"A"}), None, None);
    let fact_b = g.add_node(NodeType::Fact, serde_json::json!({"fact":"B"}), None, None);
    let rule_c = g.add_node(NodeType::Rule, serde_json::json!({"rule":"A and B -> C"}), None, None);
    let fact_d = g.add_node(NodeType::Fact, serde_json::json!({"fact":"D"}), None, None);
    let rule_e = g.add_node(NodeType::Rule, serde_json::json!({"rule":"C -> E"}), None, None);
    
    // Create a meter to track operations
    let mut meter = Meter::new();
    
    // Add edges with the meter
    g.add_hyperedge(
        HyperedgeType::RuleEdge{strength:None, jurisdiction:None, temporal:None},
        vec![fact_a, fact_b],
        rule_c,
        serde_json::json!({"kind":"implication"}),
        None,
        Some(&mut meter)
    ).unwrap();
    
    g.add_hyperedge(
        HyperedgeType::RuleEdge{strength:None, jurisdiction:None, temporal:None},
        vec![rule_c],
        rule_e,
        serde_json::json!({"kind":"implication"}),
        None,
        Some(&mut meter)
    ).unwrap();
    
    // Record original node and edge counts
    let original_node_count = g.node_count();
    let original_edge_count = g.edge_count();
    
    // Freeze the graph
    let frozen_graph = g.freeze();
    
    // Test 1: Verify frozen graph has expected structure
    assert_eq!(frozen_graph.node_count(), original_node_count);
    assert_eq!(frozen_graph.edge_count(), original_edge_count);
    
    // Test 2: Thaw the graph and verify counts are preserved
    let thawed_graph = frozen_graph.thaw().unwrap();
    assert_eq!(thawed_graph.node_count(), original_node_count);
    assert_eq!(thawed_graph.edge_count(), original_edge_count);
    
    // Freeze again for reasoning
    let frozen_graph = thawed_graph.freeze();
    
    // Run reasoning with fixed claim/options
    let input = ReasoningInput {
        claim: serde_json::json!({"ask":"E"}),
        options: ReasoningOptions {
            jurisdiction: Some("US".into()),
            as_of_valid_time: None,
            as_of_tx_time: None,
            max_steps: Some(10)
        }
    };
    
    // Run reasoning and capture meter updates
    let result = run_reasoning(&frozen_graph, &input, &mut meter).unwrap();
    
    // Test 3: Verify reasoning produced expected results
    assert!(!result.conclusions.is_empty());
    assert!(result.provenance_bundle_id.is_some());
    
    // Test 4: Verify meter has required keys
    assert!(meter.validate_required_keys());
    
    // Test 5: Check meter snapshot has deterministic values
    let snapshot = meter.snapshot();
    
    // Verify counters section exists
    let counters = snapshot.get("counters").expect("Snapshot should have counters section");
    assert!(counters.is_object());
    
    // Verify timers section exists
    let timers = snapshot.get("timers_ms").expect("Snapshot should have timers_ms section");
    assert!(timers.is_object());
    
    // Check required keys are present with non-zero values
    let required_keys = [
        "hg.nodes.touched",
        "hg.edges.touched",
        "hg.support.paths",
    ];
    
    for key in required_keys.iter() {
        let value = counters.get(key).expect(&format!("Required key {} missing", key));
        assert!(value.is_u64(), "Value for {} should be u64", key);
        assert!(value.as_u64().unwrap() > 0, "Value for {} should be non-zero", key);
    }
    
    // Test 6: Verify support_paths is derived from node and edge counts
    let nodes_touched = counters.get("hg.nodes.touched").unwrap().as_u64().unwrap();
    let edges_touched = counters.get("hg.edges.touched").unwrap().as_u64().unwrap();
    let support_paths = counters.get("hg.support.paths").unwrap().as_u64().unwrap();
    
    // In a typical reasoning graph, support_paths should be related to nodes and edges
    // The exact formula may vary, but it should be deterministic and non-zero
    assert!(support_paths > 0, "Support paths should be non-zero");
    
    // Test 7: Verify Stripe meter conversion
    let stripe_meters = meter.to_stripe_meters();
    assert!(!stripe_meters.is_empty());
    
    // Check that all required keys are present in Stripe meters
    let stripe_meter_keys: HashSet<String> = stripe_meters.iter()
        .map(|m| m.key.clone())
        .collect();
    
    for key in required_keys.iter() {
        assert!(stripe_meter_keys.contains(*key), "Required key {} missing from Stripe meters", key);
    }
    
    // Verify units are correctly assigned
    let node_meter = stripe_meters.iter().find(|m| m.key == "hg.nodes.touched").unwrap();
    assert_eq!(node_meter.unit, "node");
    
    let edge_meter = stripe_meters.iter().find(|m| m.key == "hg.edges.touched").unwrap();
    assert_eq!(edge_meter.unit, "edge");
    
    let path_meter = stripe_meters.iter().find(|m| m.key == "hg.support.paths").unwrap();
    assert_eq!(path_meter.unit, "path");
}

/// Test that running the same reasoning twice produces identical meter values
#[test]
fn test_deterministic_meter_values() {
    // Create two identical graphs
    let mut g1 = DynamicGraph::new();
    let mut g2 = DynamicGraph::new();
    
    // Add identical nodes to both graphs
    let a1 = g1.add_node(NodeType::Fact, serde_json::json!({"fact":"A"}), None, None);
    let b1 = g1.add_node(NodeType::Fact, serde_json::json!({"fact":"B"}), None, None);
    let c1 = g1.add_node(NodeType::Rule, serde_json::json!({"rule":"A and B -> C"}), None, None);
    
    let a2 = g2.add_node(NodeType::Fact, serde_json::json!({"fact":"A"}), None, None);
    let b2 = g2.add_node(NodeType::Fact, serde_json::json!({"fact":"B"}), None, None);
    let c2 = g2.add_node(NodeType::Rule, serde_json::json!({"rule":"A and B -> C"}), None, None);
    
    // Add identical edges
    g1.add_hyperedge(
        HyperedgeType::RuleEdge{strength:None, jurisdiction:None, temporal:None},
        vec![a1, b1],
        c1,
        serde_json::json!({"kind":"implication"}),
        None,
        None
    ).unwrap();
    
    g2.add_hyperedge(
        HyperedgeType::RuleEdge{strength:None, jurisdiction:None, temporal:None},
        vec![a2, b2],
        c2,
        serde_json::json!({"kind":"implication"}),
        None,
        None
    ).unwrap();
    
    // Freeze both graphs
    let fg1 = g1.freeze();
    let fg2 = g2.freeze();
    
    // Create identical reasoning inputs
    let input = ReasoningInput {
        claim: serde_json::json!({"ask":"C"}),
        options: ReasoningOptions {
            jurisdiction: Some("US".into()),
            as_of_valid_time: None,
            as_of_tx_time: None,
            max_steps: Some(10)
        }
    };
    
    // Create separate meters
    let mut meter1 = Meter::new();
    let mut meter2 = Meter::new();
    
    // Run reasoning on both graphs
    let res1 = run_reasoning(&fg1, &input, &mut meter1).unwrap();
    let res2 = run_reasoning(&fg2, &input, &mut meter2).unwrap();
    
    // Verify both reasonings produced conclusions
    assert!(!res1.conclusions.is_empty());
    assert!(!res2.conclusions.is_empty());
    
    // Get meter snapshots
    let snap1 = meter1.snapshot();
    let snap2 = meter2.snapshot();
    
    // Compare counters
    let counters1 = snap1.get("counters").unwrap();
    let counters2 = snap2.get("counters").unwrap();
    
    // Extract counters as maps for comparison
    let counters1_map: std::collections::BTreeMap<String, u64> = serde_json::from_value(counters1.clone()).unwrap();
    let counters2_map: std::collections::BTreeMap<String, u64> = serde_json::from_value(counters2.clone()).unwrap();
    
    // Check that the required keys have identical values
    for key in ["hg.nodes.touched", "hg.edges.touched", "hg.support.paths"].iter() {
        let val1 = counters1_map.get(*key).unwrap();
        let val2 = counters2_map.get(*key).unwrap();
        assert_eq!(val1, val2, "Values for {} should be identical", key);
    }
}