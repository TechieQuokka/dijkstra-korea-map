//! Data models for Dijkstra algorithm

mod node;
mod edge;

pub use node::Node;
pub use edge::Edge;

/// Node ID type (OSM ID)
pub type NodeId = i64;

/// Distance in meters
pub type Distance = f64;
