//! Graph module for adjacency cache

mod cache;
mod preload;

pub use cache::{AdjacencyCache, CacheStats};
pub use preload::PreloadedGraph;
