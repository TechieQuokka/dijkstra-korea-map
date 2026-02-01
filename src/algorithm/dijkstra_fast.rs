//! Fast Dijkstra's algorithm using preloaded graph

use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, HashSet};

use crate::graph::PreloadedGraph;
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
        // Reverse ordering for min-heap
        other
            .distance
            .partial_cmp(&self.distance)
            .unwrap_or(Ordering::Equal)
    }
}

/// Result of pathfinding
#[derive(Debug)]
pub struct FastPathResult {
    pub path: Vec<NodeId>,
    pub total_distance_m: Distance,
    pub nodes_visited: usize,
}

impl std::fmt::Display for FastPathResult {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "=== Path Result ===")?;
        writeln!(f, "Total distance: {:.2} m ({:.2} km)", self.total_distance_m, self.total_distance_m / 1000.0)?;
        writeln!(f, "Nodes visited: {}", self.nodes_visited)?;
        writeln!(f, "Path length: {} nodes", self.path.len())?;
        Ok(())
    }
}

/// Fast Dijkstra using preloaded graph (no DB queries during search)
pub struct DijkstraFast<'a> {
    graph: &'a PreloadedGraph,
}

impl<'a> DijkstraFast<'a> {
    pub fn new(graph: &'a PreloadedGraph) -> Self {
        Self { graph }
    }

    /// Find shortest path from start to end
    pub fn find_path(&self, start: NodeId, end: NodeId) -> Option<FastPathResult> {
        // Check if nodes exist
        if !self.graph.contains(start) {
            println!("Start node {} not in graph", start);
            return None;
        }
        if !self.graph.contains(end) {
            println!("End node {} not in graph", end);
            return None;
        }

        let mut distances: HashMap<NodeId, Distance> = HashMap::new();
        let mut predecessors: HashMap<NodeId, NodeId> = HashMap::new();
        let mut visited: HashSet<NodeId> = HashSet::new();
        let mut priority_queue = BinaryHeap::new();

        // Initialize
        distances.insert(start, 0.0);
        priority_queue.push(QueueEntry {
            node_id: start,
            distance: 0.0,
        });

        // Main loop
        while let Some(QueueEntry { node_id, distance }) = priority_queue.pop() {
            // Found destination
            if node_id == end {
                let path = Self::reconstruct_path(&predecessors, start, end);
                return Some(FastPathResult {
                    path,
                    total_distance_m: distance,
                    nodes_visited: visited.len(),
                });
            }

            // Skip if already visited
            if visited.contains(&node_id) {
                continue;
            }

            // Mark as visited
            visited.insert(node_id);

            // Get neighbors from preloaded graph (O(1) lookup!)
            for &(neighbor, edge_distance) in self.graph.get_neighbors(node_id) {
                if visited.contains(&neighbor) {
                    continue;
                }

                let new_distance = distance + edge_distance;

                let is_better = match distances.get(&neighbor) {
                    Some(&current_dist) => new_distance < current_dist,
                    None => true,
                };

                if is_better {
                    distances.insert(neighbor, new_distance);
                    predecessors.insert(neighbor, node_id);
                    priority_queue.push(QueueEntry {
                        node_id: neighbor,
                        distance: new_distance,
                    });
                }
            }
        }

        // No path found
        None
    }

    /// Reconstruct path from predecessors map
    fn reconstruct_path(
        predecessors: &HashMap<NodeId, NodeId>,
        start: NodeId,
        end: NodeId,
    ) -> Vec<NodeId> {
        let mut path = Vec::new();
        let mut current = end;

        while current != start {
            path.push(current);
            match predecessors.get(&current) {
                Some(&prev) => current = prev,
                None => break,
            }
        }
        path.push(start);
        path.reverse();

        path
    }
}
