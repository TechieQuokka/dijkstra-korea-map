//! Dijkstra Algorithm for Korea Map - CLI

use std::time::Instant;

use anyhow::Result;
use clap::{Parser, Subcommand};

use dijkstra_algorithm_for_korea_map::{
    algorithm::{DijkstraFast, Dijkstra},
    db::DbClient,
    graph::{AdjacencyCache, PreloadedGraph},
    NodeId,
};

#[derive(Parser)]
#[command(name = "dijkstra-korea")]
#[command(about = "Find shortest path on Korea road network")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Find shortest path (FAST - preloads Seoul data)
    Fast {
        /// Start node ID
        #[arg(short, long)]
        start: NodeId,

        /// End node ID
        #[arg(short, long)]
        end: NodeId,
    },

    /// Find shortest path (SLOW - queries DB each step)
    Path {
        /// Start node ID
        #[arg(short, long)]
        start: NodeId,

        /// End node ID
        #[arg(short, long)]
        end: NodeId,
    },

    /// Test with random Seoul nodes (FAST mode)
    Test {
        /// Number of random tests
        #[arg(short, long, default_value = "1")]
        count: i32,
    },

    /// Search nodes by name
    Search {
        /// Name to search for
        #[arg(short, long)]
        name: String,
    },

    /// Check if a node exists in the graph
    Check {
        /// Node ID to check
        #[arg(short, long)]
        node: NodeId,
    },

    /// Show graph statistics
    Stats,
}

#[tokio::main]
async fn main() -> Result<()> {
    // Load environment variables
    dotenv::dotenv().ok();

    // Get database URL
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgresql://postgres:2147483647@localhost:5432/osm_korea".to_string());

    // Connect to database
    println!("Connecting to database...");
    let db_client = DbClient::new(&database_url).await?;
    db_client.test_connection().await?;
    println!("Connected!\n");

    // Parse CLI
    let cli = Cli::parse();

    match cli.command {
        Commands::Fast { start, end } => {
            run_fast_pathfinding(&db_client, start, end).await?;
        }
        Commands::Path { start, end } => {
            run_slow_pathfinding(db_client, start, end).await?;
        }
        Commands::Test { count } => {
            run_fast_test(&db_client, count).await?;
        }
        Commands::Search { name } => {
            search_nodes(&db_client, &name).await?;
        }
        Commands::Check { node } => {
            check_node(db_client, node).await?;
        }
        Commands::Stats => {
            show_stats(&db_client).await?;
        }
    }

    Ok(())
}

async fn run_fast_pathfinding(db_client: &DbClient, start: NodeId, end: NodeId) -> Result<()> {
    // Preload Seoul graph
    let load_timer = Instant::now();
    let graph = PreloadedGraph::load_seoul(db_client).await?;
    let load_time = load_timer.elapsed();
    println!("Graph loaded in {:?}\n", load_time);

    println!("Finding path from {} to {}...\n", start, end);

    // Run Dijkstra
    let dijkstra = DijkstraFast::new(&graph);
    let timer = Instant::now();
    let result = dijkstra.find_path(start, end);
    let elapsed = timer.elapsed();

    match result {
        Some(path_result) => {
            println!("{}", path_result);
            println!("Search time: {:?}", elapsed);

            // Get path details with names
            println!("\n=== Route Details ===");
            let path_details = db_client.get_path_details(&path_result.path).await?;

            let mut current_road: Option<String> = None;
            let mut step = 1;

            for (i, info) in path_details.iter().enumerate() {
                // Check if road changed
                let road_changed = info.road_name.is_some() && info.road_name != current_road;

                // Show start point
                if i == 0 {
                    let name = info.node_name.as_deref().unwrap_or("출발지");
                    println!("{:2}. {} (시작)", step, name);
                    step += 1;
                    if let Some(ref road) = info.road_name {
                        println!("    → {} 진입", road);
                        current_road = Some(road.clone());
                    }
                }
                // Show road changes
                else if road_changed {
                    if let Some(ref road) = info.road_name {
                        println!("{:2}. {} 으로 진입", step, road);
                        current_road = Some(road.clone());
                        step += 1;
                    }
                }
                // Show named points of interest
                else if info.node_name.is_some() {
                    println!("{:2}. {} 경유", step, info.node_name.as_ref().unwrap());
                    step += 1;
                }

                // Show end point
                if i == path_details.len() - 1 {
                    let name = info.node_name.as_deref().unwrap_or("도착지");
                    println!("{:2}. {} (도착)", step, name);
                }
            }

            println!("\nTotal time (load + search): {:?}", load_time + elapsed);
        }
        None => {
            println!("No path found from {} to {}", start, end);
        }
    }

    Ok(())
}

async fn run_slow_pathfinding(db_client: DbClient, start: NodeId, end: NodeId) -> Result<()> {
    println!("Finding path from {} to {} (SLOW mode)...\n", start, end);

    // Check if nodes exist
    if !db_client.node_exists_in_edges(start).await? {
        println!("Error: Start node {} not found in road network", start);
        return Ok(());
    }
    if !db_client.node_exists_in_edges(end).await? {
        println!("Error: End node {} not found in road network", end);
        return Ok(());
    }

    // Create Dijkstra instance
    let cache = AdjacencyCache::new(db_client.clone());
    let mut dijkstra = Dijkstra::new(cache);

    // Find path
    let timer = Instant::now();
    let result = dijkstra.find_path(start, end).await?;
    let elapsed = timer.elapsed();

    match result {
        Some(path_result) => {
            println!("{}", path_result);
            println!("Time: {:?}", elapsed);
            println!("{}", dijkstra.cache_stats());
        }
        None => {
            println!("No path found from {} to {}", start, end);
        }
    }

    Ok(())
}

async fn run_fast_test(db_client: &DbClient, count: i32) -> Result<()> {
    println!("Loading Seoul graph...");
    let load_timer = Instant::now();
    let graph = PreloadedGraph::load_seoul(db_client).await?;
    let load_time = load_timer.elapsed();
    println!("Graph loaded in {:?}", load_time);
    println!("Nodes: {}, Edges: {}\n", graph.node_count(), graph.edge_count());

    // Get random Seoul nodes
    let nodes = db_client.get_seoul_sample_nodes(count * 2).await?;

    if nodes.len() < 2 {
        println!("Error: Not enough nodes found in Seoul area");
        return Ok(());
    }

    let dijkstra = DijkstraFast::new(&graph);

    for i in 0..count as usize {
        let start = nodes[i * 2 % nodes.len()];
        let end = nodes[(i * 2 + 1) % nodes.len()];

        println!("--- Test {} ---", i + 1);
        println!("Start: {}, End: {}", start, end);

        let timer = Instant::now();
        let result = dijkstra.find_path(start, end);
        let elapsed = timer.elapsed();

        match result {
            Some(path_result) => {
                println!(
                    "Distance: {:.2} km, Nodes visited: {}, Path length: {}",
                    path_result.total_distance_m / 1000.0,
                    path_result.nodes_visited,
                    path_result.path.len()
                );
            }
            None => {
                println!("No path found");
            }
        }
        println!("Time: {:?}\n", elapsed);
    }

    Ok(())
}

async fn search_nodes(db_client: &DbClient, name: &str) -> Result<()> {
    println!("Searching for nodes with name containing '{}'...\n", name);

    let results = db_client.find_nodes_by_name(name).await?;

    if results.is_empty() {
        println!("No nodes found");
    } else {
        println!("Found {} nodes:", results.len());
        for (id, node_name) in results {
            println!("  {} - {}", id, node_name);
        }
    }

    Ok(())
}

async fn check_node(db_client: DbClient, node_id: NodeId) -> Result<()> {
    println!("Checking node {}...\n", node_id);

    // Check if node exists in edges
    let in_edges = db_client.node_exists_in_edges(node_id).await?;
    println!("In road network: {}", if in_edges { "Yes" } else { "No" });

    // Get node coordinates
    if let Some(node) = db_client.get_node(node_id).await? {
        println!("Coordinates: ({:.6}, {:.6})", node.lat, node.lon);
    } else {
        println!("Node not found in nodes table");
    }

    // Get neighbor count
    if in_edges {
        let mut cache = AdjacencyCache::new(db_client);
        let neighbors = cache.get_neighbors(node_id).await?;
        println!("Neighbors: {} connections", neighbors.len());
    }

    Ok(())
}

async fn show_stats(db_client: &DbClient) -> Result<()> {
    println!("Loading Seoul graph for statistics...\n");

    let timer = Instant::now();
    let graph = PreloadedGraph::load_seoul(db_client).await?;
    let elapsed = timer.elapsed();

    println!("=== Seoul Graph Statistics ===");
    println!("Load time: {:?}", elapsed);
    println!("Nodes: {}", graph.node_count());
    println!("Edges: {}", graph.edge_count());

    // Estimate memory usage
    let node_size = std::mem::size_of::<NodeId>();
    let edge_size = std::mem::size_of::<(NodeId, f64)>();
    let estimated_memory = graph.node_count() * node_size + graph.edge_count() * edge_size;
    println!("Estimated memory: {:.2} MB", estimated_memory as f64 / 1_000_000.0);

    Ok(())
}
