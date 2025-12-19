use crate::{dto::*, errors::*, meter::Meter};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use tracing::{debug, instrument};

#[derive(Debug, Default)]
pub struct DynamicGraph {
    next_node: u64,
    next_edge: u64,
    nodes: Vec<Node>,
    edges: Vec<Hyperedge>,
}

/// A frozen graph with CSR-like adjacency arrays for fast neighborhood queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FrozenGraph {
    pub nodes: Vec<Node>,
    pub edges: Vec<Hyperedge>,
    
    // CSR-like adjacency structure for fast neighborhood queries
    #[serde(default)]
    pub node_to_incoming_edges: HashMap<NodeId, Vec<HyperedgeId>>,
    
    #[serde(default)]
    pub node_to_outgoing_edges: HashMap<NodeId, Vec<HyperedgeId>>,
}

impl DynamicGraph {
    pub fn new() -> Self {
        Self::default()
    }
    
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }
    
    pub fn edge_count(&self) -> usize {
        self.edges.len()
    }

    #[instrument(level = "debug", skip(payload))]
    pub fn add_node(
        &mut self,
        node_type: NodeType,
        payload: serde_json::Value,
        temporal: Option<Bitemporal>,
        prov_ref: Option<String>,
    ) -> NodeId {
        let id = NodeId(self.next_node);
        self.next_node += 1;
        debug!(node_id = ?id, ?node_type, "Adding node");
        self.nodes.push(Node {
            id,
            node_type,
            payload,
            temporal,
            prov_ref,
        });
        id
    }

    #[instrument(level = "debug", skip(payload))]
    pub fn add_hyperedge(
        &mut self,
        edge_type: HyperedgeType,
        tail: Vec<NodeId>,
        head: NodeId,
        payload: serde_json::Value,
        prov_ref: Option<String>,
        meter: Option<&mut Meter>,
    ) -> EngineResult<HyperedgeId> {
        if tail.is_empty() {
            return Err(EngineError::Validation(
                "hyperedge tail must not be empty".to_string(),
            ));
        }
        let id = HyperedgeId(self.next_edge);
        self.next_edge += 1;
        
        debug!(edge_id = ?id, ?edge_type, ?head, tail_len = tail.len(), "Adding hyperedge");
        
        self.edges.push(Hyperedge {
            id,
            edge_type,
            tail,
            head,
            payload,
            prov_ref,
        });
        
        // Increment meter if provided
        if let Some(m) = meter {
            m.inc("hg.statements.edge", 1);
        }
        
        Ok(id)
    }

    #[instrument(level = "debug")]
    pub fn freeze(self) -> FrozenGraph {
        debug!(node_count = self.nodes.len(), edge_count = self.edges.len(), "Freezing graph");
        
        // Build adjacency structures
        let mut node_to_incoming_edges: HashMap<NodeId, Vec<HyperedgeId>> = HashMap::new();
        let mut node_to_outgoing_edges: HashMap<NodeId, Vec<HyperedgeId>> = HashMap::new();
        
        // Initialize empty vectors for all nodes
        for node in &self.nodes {
            node_to_incoming_edges.insert(node.id, Vec::new());
            node_to_outgoing_edges.insert(node.id, Vec::new());
        }
        
        // Populate adjacency structures
        for edge in &self.edges {
            // Add to head's incoming edges
            node_to_incoming_edges
                .entry(edge.head)
                .or_insert_with(Vec::new)
                .push(edge.id);
            
            // Add to each tail node's outgoing edges
            for tail_node in &edge.tail {
                node_to_outgoing_edges
                    .entry(*tail_node)
                    .or_insert_with(Vec::new)
                    .push(edge.id);
            }
        }
        
        FrozenGraph {
            nodes: self.nodes,
            edges: self.edges,
            node_to_incoming_edges,
            node_to_outgoing_edges,
        }
    }
}

impl FrozenGraph {
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }
    
    pub fn edge_count(&self) -> usize {
        self.edges.len()
    }
    
    /// Get all neighboring nodes (both incoming and outgoing)
    #[instrument(level = "debug", skip_all)]
    pub fn neighbors(&self, node_id: NodeId) -> HashSet<NodeId> {
        let mut neighbors = HashSet::new();
        
        // Add nodes from incoming edges (tail nodes)
        if let Some(incoming) = self.node_to_incoming_edges.get(&node_id) {
            for edge_id in incoming {
                if let Some(edge) = self.edges.iter().find(|e| e.id == *edge_id) {
                    for tail_node in &edge.tail {
                        neighbors.insert(*tail_node);
                    }
                }
            }
        }
        
        // Add nodes from outgoing edges (head nodes)
        if let Some(outgoing) = self.node_to_outgoing_edges.get(&node_id) {
            for edge_id in outgoing {
                if let Some(edge) = self.edges.iter().find(|e| e.id == *edge_id) {
                    neighbors.insert(edge.head);
                }
            }
        }
        
        // Remove self if present
        neighbors.remove(&node_id);
        
        debug!(node_id = ?node_id, neighbor_count = neighbors.len(), "Found neighbors");
        neighbors
    }
    
    /// Convert a frozen graph back to a dynamic graph
    #[instrument(level = "debug")]
    pub fn thaw(&self) -> EngineResult<DynamicGraph> {
        debug!(node_count = self.nodes.len(), edge_count = self.edges.len(), "Thawing graph");
        
        // Find the highest node and edge IDs to set next_node and next_edge
        let next_node = self.nodes.iter()
            .map(|n| n.id.0)
            .max()
            .map(|id| id + 1)
            .unwrap_or(0);
            
        let next_edge = self.edges.iter()
            .map(|e| e.id.0)
            .max()
            .map(|id| id + 1)
            .unwrap_or(0);
        
        // Create a new dynamic graph with the same nodes and edges
        let dynamic_graph = DynamicGraph {
            next_node,
            next_edge,
            nodes: self.nodes.clone(),
            edges: self.edges.clone(),
        };
        
        Ok(dynamic_graph)
    }
}
