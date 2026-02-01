//! Dijkstra's shortest path algorithm implementation

use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, HashSet};

use anyhow::Result;

use crate::graph::AdjacencyCache;
use crate::models::{Distance, NodeId};

/// Entry in the priority queue
#[derive(Debug, Clone)]
struct QueueEntry {
    node_id: NodeId,
    distance: Distance,
}

impl PartialEq for QueueEntry {
    fn eq(&self, other: &Self) -> bool {
        self.distance == other.distance
    }
}

impl Eq for QueueEntry {}

impl PartialOrd for QueueEntry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for QueueEntry {
    fn cmp(&self, other: &Self) -> Ordering {
        // Reverse ordering for min-heap (smaller distance = higher priority)
        other
            .distance
            .partial_cmp(&self.distance)
            .unwrap_or(Ordering::Equal)
    }
}

/// Result of pathfinding
#[derive(Debug)]
pub struct PathResult {
    pub path: Vec<NodeId>,
    pub total_distance_m: Distance,
    pub nodes_visited: usize,
}

impl std::fmt::Display for PathResult {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "=== Path Result ===")?;
        writeln!(f, "Total distance: {:.2} m ({:.2} km)", self.total_distance_m, self.total_distance_m / 1000.0)?;
        writeln!(f, "Nodes visited: {}", self.nodes_visited)?;
        writeln!(f, "Path length: {} nodes", self.path.len())?;
        writeln!(f, "Path: {:?}", self.path)?;
        Ok(())
    }
}

/// Dijkstra's algorithm implementation
pub struct Dijkstra {
    cache: AdjacencyCache,
    distances: HashMap<NodeId, Distance>,
    predecessors: HashMap<NodeId, NodeId>,
    visited: HashSet<NodeId>,
}

impl Dijkstra {
    pub fn new(cache: AdjacencyCache) -> Self {
        Self {
            cache,
            distances: HashMap::new(),
            predecessors: HashMap::new(),
            visited: HashSet::new(),
        }
    }

    /// Find shortest path from start to end
    pub async fn find_path(&mut self, start: NodeId, end: NodeId) -> Result<Option<PathResult>> {
        // Reset state
        self.distances.clear();
        self.predecessors.clear();
        self.visited.clear();

        // Initialize
        let mut priority_queue = BinaryHeap::new();
        self.distances.insert(start, 0.0);
        priority_queue.push(QueueEntry {
            node_id: start,
            distance: 0.0,
        });

        // Main loop
        while let Some(QueueEntry { node_id, distance }) = priority_queue.pop() {
            // Found destination
            if node_id == end {
                let path = self.reconstruct_path(start, end);
                return Ok(Some(PathResult {
                    path,
                    total_distance_m: distance,
                    nodes_visited: self.visited.len(),
                }));
            }

            // Skip if already visited
            if self.visited.contains(&node_id) {
                continue;
            }

            // Mark as visited
            self.visited.insert(node_id);

            // Get neighbors (from cache or DB)
            let neighbors = self.cache.get_neighbors(node_id).await?;

            for neighbor in neighbors {
                // Skip if already visited
                if self.visited.contains(&neighbor.node_id) {
                    continue;
                }

                let new_distance = distance + neighbor.distance_m;

                // Check if this is a better path
                let is_better = match self.distances.get(&neighbor.node_id) {
                    Some(&current_dist) => new_distance < current_dist,
                    None => true,
                };

                if is_better {
                    self.distances.insert(neighbor.node_id, new_distance);
                    self.predecessors.insert(neighbor.node_id, node_id);
                    priority_queue.push(QueueEntry {
                        node_id: neighbor.node_id,
                        distance: new_distance,
                    });
                }
            }
        }

        // No path found
        Ok(None)
    }

    /// Reconstruct path from predecessors map
    fn reconstruct_path(&self, start: NodeId, end: NodeId) -> Vec<NodeId> {
        let mut path = Vec::new();
        let mut current = end;

        while current != start {
            path.push(current);
            match self.predecessors.get(&current) {
                Some(&prev) => current = prev,
                None => break,
            }
        }
        path.push(start);
        path.reverse();

        path
    }

    /// Get cache statistics
    pub fn cache_stats(&self) -> crate::graph::CacheStats {
        self.cache.stats()
    }
}
