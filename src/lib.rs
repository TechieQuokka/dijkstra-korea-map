//! Dijkstra Algorithm for Korea Map
//!
//! This library provides shortest path finding on Korea's road network
//! using Dijkstra's algorithm with PostgreSQL-backed OSM data.

pub mod algorithm;
pub mod db;
pub mod graph;
pub mod models;

pub use algorithm::{Dijkstra, DijkstraFast, PathResult, FastPathResult};
pub use db::DbClient;
pub use graph::{AdjacencyCache, PreloadedGraph};
pub use models::{Distance, Edge, Node, NodeId};
