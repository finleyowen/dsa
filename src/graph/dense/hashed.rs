//! Dense hashed graph module
//!
//! Defines graph types whose vertices are associated with indices in the edges
//! array through a hashmap.

use std::{collections::HashMap, hash::Hash};

use crate::graph::{dense::indexed::IndexedDenseGraph, error::GraphError};

/// A dense graph with direction and weight. The vertices and edges can be of
/// any type (but vertices must implement `Hash` and `Eq` since they're stored
/// in a `HashMap`).
///
/// When using this data structure, all vertices need to be unique, and two
/// vertices may only be joined by one edge in each direction at a time.
///
/// The data structure stores the vertices in a `HashMap` giving `O(1)` access
/// to the indices corresponding to each vertex. It uses an `IndexedDenseGraph`
/// to store and operate on the edges.
pub struct DenseGraph<V: Hash + Eq, E> {
    vertices: HashMap<V, usize>,
    indexed: IndexedDenseGraph<E>,
}

impl<V: Hash + Eq, E> DenseGraph<V, E> {
    /// Create a new empty graph.
    pub fn new() -> Self {
        Self {
            vertices: HashMap::new(),
            indexed: IndexedDenseGraph::new(),
        }
    }

    /// Get the number of vertices in the graph.
    pub fn get_num_vertices(&self) -> usize {
        self.indexed.get_num_vertices()
    }

    /// Add a new vertex to the graph with no ingoing or outgoing edges.
    pub fn add_vertex(&mut self, v: V) -> Result<(), GraphError> {
        if self.vertices.contains_key(&v) {
            return Err(GraphError::VertexAlreadyExists);
        }
        self.vertices.insert(v, self.indexed.get_num_vertices());
        self.indexed.add_vertex();
        Ok(())
    }

    /// Get an edge connecting two vertices.
    ///
    /// Panics if either vertex doesn't exist.
    pub fn get_edge(&self, from: &V, to: &V) -> &Option<E> {
        let i_from = *self.vertices.get(from).unwrap();
        let i_to = *self.vertices.get(to).unwrap();
        return self.indexed.get_edge(i_from, i_to);
    }

    /// Get an edge connecting two vertices.
    ///
    /// Returns `Err` if either index doesn't exist.
    pub fn get_edge_checked(&self, from: &V, to: &V) -> Result<&Option<E>, GraphError> {
        if let Some(i_from) = self.vertices.get(from) {
            if let Some(i_to) = self.vertices.get(to) {
                return Ok(self.indexed.get_edge(*i_from, *i_to));
            }
        }
        Err(GraphError::VertexDoesNotExist)
    }

    /// Set the value of an edge connecting two vertices.
    ///
    /// Panics if either vertex don't exist.
    pub fn set_edge(&mut self, from: &V, to: &V, e: E) {
        let i_from = *self.vertices.get(from).unwrap();
        let i_to = *self.vertices.get(to).unwrap();
        self.indexed.set_edge(i_from, i_to, e);
    }

    /// Set the value of an edge connecting two vertices.
    ///
    /// Returns `Err` if either vertex doesn't exist.
    pub fn set_edge_checked(&mut self, from: &V, to: &V, e: E) -> Result<(), GraphError> {
        if let Some(i_from) = self.vertices.get(from) {
            if let Some(i_to) = self.vertices.get(to) {
                return self.indexed.set_edge_checked(*i_from, *i_to, e);
            }
        }
        Err(GraphError::VertexDoesNotExist)
    }

    /// Get the edges that travel from a given vertex to other vertices.
    ///
    /// Panics if the given vertex doesn't exist.
    pub fn get_outgoing_edges(&mut self, from: &V) -> Vec<&E> {
        let from_i = self.vertices.get(from).unwrap();
        self.indexed.get_outgoing_edges(*from_i)
    }

    /// Get the edges that travel from a given vertex to other vertices.
    ///
    /// Returns `Err` if the given vertex doesn't exist.
    pub fn get_outgoing_edges_checked(&mut self, from: &V) -> Result<Vec<&E>, GraphError> {
        if let Some(from_i) = self.vertices.get(from) {
            return self.indexed.get_outgoing_edges_checked(*from_i);
        }
        Err(GraphError::VertexDoesNotExist)
    }

    //
}

#[cfg(test)]
mod tests {
    use crate::graph::dense::hashed::DenseGraph;

    #[test]
    fn basic_hashed_graph_test() {
        let mut g: DenseGraph<&str, i8> = DenseGraph::new();

        assert!(g.add_vertex("A").is_ok());
        assert!(g.add_vertex("B").is_ok());
        assert!(g.add_vertex("C").is_ok());
        assert!(g.add_vertex("D").is_ok());

        assert!(g.set_edge_checked(&"A", &"B", 5).is_ok());
        assert!(g.set_edge_checked(&"B", &"C", 5).is_ok());
        assert!(g.set_edge_checked(&"A", &"D", 2).is_ok());
        assert!(g.set_edge_checked(&"D", &"C", 2).is_ok());

        assert!(g.get_outgoing_edges(&"A") == vec![&5, &2]);
        assert!(g.get_outgoing_edges(&"B") == vec![&5]);
        assert!(g.get_outgoing_edges(&"C").is_empty());
    }
}
