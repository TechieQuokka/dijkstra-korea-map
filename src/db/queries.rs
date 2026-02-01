//! Database queries for graph operations

use anyhow::Result;
use sqlx::Row;

use super::DbClient;
use crate::models::{Distance, Node, NodeId};

/// Neighbor information returned from database
#[derive(Debug, Clone)]
pub struct Neighbor {
    pub node_id: NodeId,
    pub distance_m: Distance,
    pub highway: Option<String>,
}

/// Path node information with names
#[derive(Debug, Clone)]
pub struct PathNodeInfo {
    pub node_id: NodeId,
    pub lat: f64,
    pub lon: f64,
    pub node_name: Option<String>,
    pub road_name: Option<String>,
}

impl DbClient {
    /// Get all neighbors of a node (both directions for bidirectional roads)
    pub async fn get_neighbors(&self, node_id: NodeId) -> Result<Vec<Neighbor>> {
        // Forward edges: from_node = current
        let forward_query = r#"
            SELECT to_node as neighbor, distance_m, highway
            FROM edges
            WHERE from_node = $1
        "#;

        // Reverse edges: to_node = current (only for bidirectional roads)
        let reverse_query = r#"
            SELECT from_node as neighbor, distance_m, highway
            FROM edges
            WHERE to_node = $1
              AND (oneway IS NULL OR oneway != 'yes')
        "#;

        let mut neighbors = Vec::new();

        // Execute forward query
        let forward_rows = sqlx::query(forward_query)
            .bind(node_id)
            .fetch_all(self.pool())
            .await?;

        for row in forward_rows {
            neighbors.push(Neighbor {
                node_id: row.get("neighbor"),
                distance_m: row.get("distance_m"),
                highway: row.get("highway"),
            });
        }

        // Execute reverse query
        let reverse_rows = sqlx::query(reverse_query)
            .bind(node_id)
            .fetch_all(self.pool())
            .await?;

        for row in reverse_rows {
            neighbors.push(Neighbor {
                node_id: row.get("neighbor"),
                distance_m: row.get("distance_m"),
                highway: row.get("highway"),
            });
        }

        Ok(neighbors)
    }

    /// Get node coordinates by ID
    pub async fn get_node(&self, node_id: NodeId) -> Result<Option<Node>> {
        let query = r#"
            SELECT osm_id, ST_Y(geom) as lat, ST_X(geom) as lon
            FROM nodes
            WHERE osm_id = $1
        "#;

        let row = sqlx::query(query)
            .bind(node_id)
            .fetch_optional(self.pool())
            .await?;

        Ok(row.map(|r| Node::new(r.get("osm_id"), r.get("lat"), r.get("lon"))))
    }

    /// Check if a node exists in the edges table
    pub async fn node_exists_in_edges(&self, node_id: NodeId) -> Result<bool> {
        let query = r#"
            SELECT EXISTS(
                SELECT 1 FROM edges WHERE from_node = $1 OR to_node = $1
            ) as exists
        "#;

        let row = sqlx::query(query)
            .bind(node_id)
            .fetch_one(self.pool())
            .await?;

        Ok(row.get("exists"))
    }

    /// Find nodes by name (partial match)
    pub async fn find_nodes_by_name(&self, name: &str) -> Result<Vec<(NodeId, String)>> {
        let query = r#"
            SELECT osm_id, tags->>'name' as name
            FROM nodes
            WHERE tags->>'name' ILIKE $1
            LIMIT 10
        "#;

        let pattern = format!("%{}%", name);
        let rows = sqlx::query(query)
            .bind(pattern)
            .fetch_all(self.pool())
            .await?;

        let results = rows
            .iter()
            .map(|r| {
                let id: NodeId = r.get("osm_id");
                let name: String = r.get("name");
                (id, name)
            })
            .collect();

        Ok(results)
    }

    /// Get path node details (coordinates, names, road info)
    pub async fn get_path_details(&self, path: &[NodeId]) -> Result<Vec<PathNodeInfo>> {
        if path.is_empty() {
            return Ok(vec![]);
        }

        let mut results = Vec::with_capacity(path.len());

        for i in 0..path.len() {
            let node_id = path[i];

            // Get node coordinates and name
            let node_query = r#"
                SELECT osm_id, ST_Y(geom) as lat, ST_X(geom) as lon, tags->>'name' as name
                FROM nodes
                WHERE osm_id = $1
            "#;

            let node_row = sqlx::query(node_query)
                .bind(node_id)
                .fetch_optional(self.pool())
                .await?;

            let (lat, lon, node_name): (f64, f64, Option<String>) = match node_row {
                Some(r) => (r.get("lat"), r.get("lon"), r.get("name")),
                None => (0.0, 0.0, None),
            };

            // Get road name from edge (if not last node)
            let road_name = if i < path.len() - 1 {
                let next_node = path[i + 1];
                let edge_query = r#"
                    SELECT w.tags->>'name' as road_name, e.highway
                    FROM edges e
                    JOIN ways w ON w.osm_id = e.way_id
                    WHERE (e.from_node = $1 AND e.to_node = $2)
                       OR (e.from_node = $2 AND e.to_node = $1)
                    LIMIT 1
                "#;

                let edge_row = sqlx::query(edge_query)
                    .bind(node_id)
                    .bind(next_node)
                    .fetch_optional(self.pool())
                    .await?;

                edge_row.and_then(|r| r.get::<Option<String>, _>("road_name"))
            } else {
                None
            };

            results.push(PathNodeInfo {
                node_id,
                lat,
                lon,
                node_name,
                road_name,
            });
        }

        Ok(results)
    }

    /// Get random node IDs from Seoul area for testing
    pub async fn get_seoul_sample_nodes(&self, count: i32) -> Result<Vec<NodeId>> {
        let query = r#"
            SELECT node_id FROM (
                SELECT DISTINCT e.from_node as node_id
                FROM edges e
                JOIN nodes n ON n.osm_id = e.from_node
                WHERE n.geom && ST_MakeEnvelope(126.76, 37.41, 127.18, 37.70, 4326)
            ) sub
            ORDER BY RANDOM()
            LIMIT $1
        "#;

        let rows = sqlx::query(query)
            .bind(count)
            .fetch_all(self.pool())
            .await?;

        let node_ids = rows.iter().map(|r| r.get("node_id")).collect();
        Ok(node_ids)
    }
}
