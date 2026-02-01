//! Algorithm module

mod dijkstra;
mod dijkstra_fast;

pub use dijkstra::{Dijkstra, PathResult};
pub use dijkstra_fast::{DijkstraFast, FastPathResult};
