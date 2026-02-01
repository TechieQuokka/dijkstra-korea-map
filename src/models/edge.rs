//! Edge model

use super::{Distance, NodeId};

/// Represents an edge (road segment) between two nodes
#[derive(Debug, Clone)]
pub struct Edge {
    pub from_node: NodeId,
    pub to_node: NodeId,
    pub distance_m: Distance,
    pub highway: Option<String>,
    pub oneway: Option<String>,
}

impl Edge {
    pub fn new(
        from_node: NodeId,
        to_node: NodeId,
        distance_m: Distance,
        highway: Option<String>,
        oneway: Option<String>,
    ) -> Self {
        Self {
            from_node,
            to_node,
            distance_m,
            highway,
            oneway,
        }
    }

    /// Check if this edge allows reverse traversal
    pub fn is_bidirectional(&self) -> bool {
        match &self.oneway {
            Some(val) => val != "yes",
            None => true,
        }
    }
}
