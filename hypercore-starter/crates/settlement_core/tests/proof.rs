use settlement_core::{
    dto::*,
    merkle::{batch_and_proof, leaf_hash, make_proof, verify},
};

#[test]
fn test_merkle_proof_verification() {
    // Create a small array of net positions
    let window = WindowSpec {
        window_id: "test-window".to_string(),
        start: "2025-01-01T00:00:00Z".to_string(),
        end: "2025-01-02T00:00:00Z".to_string(),
    };
    
    let positions = vec![
        NetPosition {
            counterparty: "party1".to_string(),
            amount: Money {
                currency: "USD".to_string(),
                value: "100.00".to_string(),
            },
        },
        NetPosition {
            counterparty: "party2".to_string(),
            amount: Money {
                currency: "USD".to_string(),
                value: "200.00".to_string(),
            },
        },
        NetPosition {
            counterparty: "party3".to_string(),
            amount: Money {
                currency: "EUR".to_string(),
                value: "150.00".to_string(),
            },
        },
    ];
    
    // Generate batch and merkle root
    let (root_hex, leaves) = batch_and_proof(&window, &positions).unwrap();
    
    // Test proof generation and verification for each position
    for (idx, position) in positions.iter().enumerate() {
        // Generate proof for this position
        let proof = make_proof(&window, &positions, idx).unwrap();
        
        // Verify the proof matches the expected structure
        assert_eq!(proof.value_flow_id, "vf");
        assert_eq!(proof.leaf_hash, hex::encode(leaves[idx]));
        assert_eq!(proof.root, root_hex);
        assert_eq!(proof.index, idx);
        
        // Manually compute the leaf hash to verify
        let manual_leaf = leaf_hash(
            "vf",
            &position.counterparty,
            &position.amount.currency,
            &position.amount.value,
            &window.window_id,
        );
        
        // Convert hex strings back to byte arrays for verification
        let root_bytes = hex::decode(&proof.root).unwrap();
        let mut root_array = [0u8; 32];
        root_array.copy_from_slice(&root_bytes);
        
        let siblings: Vec<[u8; 32]> = proof
            .siblings
            .iter()
            .map(|s| {
                let bytes = hex::decode(s).unwrap();
                let mut array = [0u8; 32];
                array.copy_from_slice(&bytes);
                array
            })
            .collect();
        
        // Verify the proof using the verify function
        let is_valid = verify(root_array, manual_leaf, &siblings, proof.index);
        assert!(is_valid, "Proof verification failed for position {}", idx);
    }
    
    // Test invalid proof (wrong index)
    if !positions.is_empty() {
        let proof = make_proof(&window, &positions, 0).unwrap();
        let mut invalid_proof = proof.clone();
        invalid_proof.index = positions.len() - 1; // Use a different index
        
        // Convert hex strings back to byte arrays
        let root_bytes = hex::decode(&invalid_proof.root).unwrap();
        let mut root_array = [0u8; 32];
        root_array.copy_from_slice(&root_bytes);
        
        let leaf_bytes = hex::decode(&invalid_proof.leaf_hash).unwrap();
        let mut leaf_array = [0u8; 32];
        leaf_array.copy_from_slice(&leaf_bytes);
        
        let siblings: Vec<[u8; 32]> = invalid_proof
            .siblings
            .iter()
            .map(|s| {
                let bytes = hex::decode(s).unwrap();
                let mut array = [0u8; 32];
                array.copy_from_slice(&bytes);
                array
            })
            .collect();
        
        // This should fail verification
        let is_valid = verify(root_array, leaf_array, &siblings, invalid_proof.index);
        assert!(!is_valid, "Invalid proof should fail verification");
    }
}

#[test]
fn test_empty_proof() {
    // Test with empty positions
    let window = WindowSpec {
        window_id: "empty-window".to_string(),
        start: "2025-01-01T00:00:00Z".to_string(),
        end: "2025-01-02T00:00:00Z".to_string(),
    };
    
    let positions: Vec<NetPosition> = vec![];
    
    // Generate batch and merkle root for empty set
    let (root_hex, leaves) = batch_and_proof(&window, &positions).unwrap();
    
    // Empty set should have a valid root but no leaves
    assert!(!root_hex.is_empty());
    assert!(leaves.is_empty());
    
    // Attempting to make a proof with an invalid index should fail
    let result = make_proof(&window, &positions, 0);
    assert!(result.is_err());
}