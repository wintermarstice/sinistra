//! Build graphs with separate storage and topology, then traverse them using
//! the [`Graph`](graph::Graph) interface.
//!
//! [`BasicGraph`](graph::BasicGraph) pairs storage for vertex and edge values
//! with a topology that records connections. Use the handles returned when
//! adding vertices to connect them and to start a traversal.
//!
//! # Directed graph
//!
//! This graph represents three steps in a build. An edge points from a
//! prerequisite to the step that needs it.
//!
//! ```
//! use sinistra::graph::{
//!     BasicGraph, GraphEdgesMutExt, GraphVertexSetMutExt, HashMapStorage,
//!     HashMapTopology, has_path,
//! };
//!
//! let storage = HashMapStorage::<&str, ()>::new();
//! let mut graph = BasicGraph::new(storage, HashMapTopology::new());
//! let parse = graph.add_vertex("parse");
//! let compile = graph.add_vertex("compile");
//! let link = graph.add_vertex("link");
//! graph.add_edge((), parse, compile);
//! graph.add_edge((), compile, link);
//!
//! assert!(has_path(&graph, parse, link));
//! assert!(!has_path(&graph, link, parse));
//! ```
//!
//! To visit reachable vertices instead of checking a single pair, see
//! [`bfs_vertices`](graph::bfs_vertices). For a dependency order across
//! the entire graph, see [`topological_sort`](graph::topological_sort).

pub mod graph;
