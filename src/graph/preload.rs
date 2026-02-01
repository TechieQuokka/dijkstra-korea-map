//! Preloaded graph for fast in-memory pathfinding

use std::collections::HashMap;

use anyhow::Result;
use sqlx::Row;

use crate::db::DbClient;
use crate::models::{Distance, NodeId};

/// Preloaded adjacency list for fast lookup
pub struct PreloadedGraph {
    /// Adjacency list: node_id -> [(neighbor_id, distance)]
    adjacency: HashMap<NodeId, Vec<(NodeId, Distance)>>,
}

impl PreloadedGraph {
    /// Load all edges from database (full Korea)
    pub async fn load_all(db_client: &DbClient) -> Result<Self> {
        println!("Loading all edges from database...");

        let query = r#"
            SELECT from_node, to_node, distance_m, oneway
            FROM edges
            WHERE highway IS NOT NULL
        "#;

        let rows = sqlx::query(query)
            .fetch_all(db_client.pool())
            .await?;

        let mut adjacency: HashMap<NodeId, Vec<(NodeId, Distance)>> = HashMap::new();

        for row in &rows {
            let from_node: NodeId = row.get("from_node");
            let to_node: NodeId = row.get("to_node");
            let distance: Distance = row.get("distance_m");
            let oneway: Option<String> = row.get("oneway");

            // Forward edge
            adjacency.entry(from_node)
                .or_insert_with(Vec::new)
                .push((to_node, distance));

            // Reverse edge (if bidirectional)
            let is_oneway = oneway.as_ref().map(|s| s == "yes").unwrap_or(false);
            if !is_oneway {
                adjacency.entry(to_node)
                    .or_insert_with(Vec::new)
                    .push((from_node, distance));
            }
        }

        println!("Loaded {} edges, {} nodes", rows.len(), adjacency.len());

        Ok(Self { adjacency })
    }

    /// Load edges within a bounding box (e.g., Seoul)
    pub async fn load_bbox(
        db_client: &DbClient,
        min_lon: f64,
        min_lat: f64,
        max_lon: f64,
        max_lat: f64,
    ) -> Result<Self> {
        println!("Loading edges within bounding box...");

        let query = r#"
            SELECT e.from_node, e.to_node, e.distance_m, e.oneway
            FROM edges e
            JOIN nodes n1 ON n1.osm_id = e.from_node
            JOIN nodes n2 ON n2.osm_id = e.to_node
            WHERE n1.geom && ST_MakeEnvelope($1, $2, $3, $4, 4326)
              AND n2.geom && ST_MakeEnvelope($1, $2, $3, $4, 4326)
              AND e.highway IS NOT NULL
        "#;

        let rows = sqlx::query(query)
            .bind(min_lon)
            .bind(min_lat)
            .bind(max_lon)
            .bind(max_lat)
            .fetch_all(db_client.pool())
            .await?;

        let mut adjacency: HashMap<NodeId, Vec<(NodeId, Distance)>> = HashMap::new();

        for row in &rows {
            let from_node: NodeId = row.get("from_node");
            let to_node: NodeId = row.get("to_node");
            let distance: Distance = row.get("distance_m");
            let oneway: Option<String> = row.get("oneway");

            // Forward edge
            adjacency.entry(from_node)
                .or_insert_with(Vec::new)
                .push((to_node, distance));

            // Reverse edge (if bidirectional)
            let is_oneway = oneway.as_ref().map(|s| s == "yes").unwrap_or(false);
            if !is_oneway {
                adjacency.entry(to_node)
                    .or_insert_with(Vec::new)
                    .push((from_node, distance));
            }
        }

        println!("Loaded {} edges, {} nodes", rows.len(), adjacency.len());

        Ok(Self { adjacency })
    }

    /// Load Seoul area (predefined bounding box)
    pub async fn load_seoul(db_client: &DbClient) -> Result<Self> {
        // Seoul bounding box
        Self::load_bbox(db_client, 126.76, 37.41, 127.18, 37.70).await
    }

    /// Get neighbors of a node
    pub fn get_neighbors(&self, node_id: NodeId) -> &[(NodeId, Distance)] {
        self.adjacency.get(&node_id).map(|v| v.as_slice()).unwrap_or(&[])
    }

    /// Check if node exists in graph
    pub fn contains(&self, node_id: NodeId) -> bool {
        self.adjacency.contains_key(&node_id)
    }

    /// Get number of nodes
    pub fn node_count(&self) -> usize {
        self.adjacency.len()
    }

    /// Get total number of edges
    pub fn edge_count(&self) -> usize {
        self.adjacency.values().map(|v| v.len()).sum()
    }
}
