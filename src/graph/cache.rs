//! Adjacency cache for avoiding duplicate database queries

use std::collections::HashMap;

use anyhow::Result;

use crate::db::DbClient;
use crate::models::{Distance, NodeId};

/// Cached neighbor information
#[derive(Debug, Clone)]
pub struct CachedNeighbor {
    pub node_id: NodeId,
    pub distance_m: Distance,
}

/// Cache for adjacency lists to avoid duplicate DB queries
pub struct AdjacencyCache {
    cache: HashMap<NodeId, Vec<CachedNeighbor>>,
    db_client: DbClient,
    hits: usize,
    misses: usize,
}

impl AdjacencyCache {
    pub fn new(db_client: DbClient) -> Self {
        Self {
            cache: HashMap::new(),
            db_client,
            hits: 0,
            misses: 0,
        }
    }

    /// Get neighbors of a node (from cache or database)
    pub async fn get_neighbors(&mut self, node_id: NodeId) -> Result<Vec<CachedNeighbor>> {
        // Check cache first
        if let Some(neighbors) = self.cache.get(&node_id) {
            self.hits += 1;
            return Ok(neighbors.clone());
        }

        // Cache miss - query database
        self.misses += 1;
        let db_neighbors = self.db_client.get_neighbors(node_id).await?;

        let neighbors: Vec<CachedNeighbor> = db_neighbors
            .into_iter()
            .map(|n| CachedNeighbor {
                node_id: n.node_id,
                distance_m: n.distance_m,
            })
            .collect();

        // Store in cache
        self.cache.insert(node_id, neighbors.clone());

        Ok(neighbors)
    }

    /// Get cache statistics
    pub fn stats(&self) -> CacheStats {
        CacheStats {
            size: self.cache.len(),
            hits: self.hits,
            misses: self.misses,
        }
    }

    /// Clear the cache
    pub fn clear(&mut self) {
        self.cache.clear();
        self.hits = 0;
        self.misses = 0;
    }
}

/// Cache statistics
#[derive(Debug)]
pub struct CacheStats {
    pub size: usize,
    pub hits: usize,
    pub misses: usize,
}

impl std::fmt::Display for CacheStats {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let hit_rate = if self.hits + self.misses > 0 {
            (self.hits as f64 / (self.hits + self.misses) as f64) * 100.0
        } else {
            0.0
        };
        write!(
            f,
            "Cache: {} entries, {} hits, {} misses ({:.1}% hit rate)",
            self.size, self.hits, self.misses, hit_rate
        )
    }
}
