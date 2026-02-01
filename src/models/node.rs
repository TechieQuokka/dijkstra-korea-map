//! Node model

use super::NodeId;

/// Represents a node (point) in the road network
#[derive(Debug, Clone)]
pub struct Node {
    pub osm_id: NodeId,
    pub lat: f64,
    pub lon: f64,
}

impl Node {
    pub fn new(osm_id: NodeId, lat: f64, lon: f64) -> Self {
        Self { osm_id, lat, lon }
    }
}
