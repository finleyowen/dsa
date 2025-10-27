//! Index graph module
//!
//! Defines graph types whose vertices are identified exclusively
//! by their indices in the edges array.

use crate::graph::error::GraphError;

pub struct DenseIndexGraph<E> {
    edges: Vec<Vec<Option<E>>>,
}

impl<E> DenseIndexGraph<E> {
    /// Create a new empty graph.
    pub fn new() -> Self {
        Self { edges: vec![] }
    }

    /// Reserves capacity for at least `additional` more vertices to be inserted
    /// into the edges array.
    pub fn reserve(&mut self, additional: usize) {
        self.edges.reserve(additional);
        for vertex_edges in &mut self.edges {
            vertex_edges.reserve(additional);
        }
    }

    /// Add a new vertex to the graph with no ingoing or outgoing edges.
    pub fn add_vertex(&mut self) {
        // starting with an (n-1) x (n-1) matrix, want an n x n matrix, filling
        // the new row and new column with None

        let mut new_vertex_edges: Vec<Option<E>> = vec![]; // has length 0

        for vertex_edges in &mut self.edges {
            vertex_edges.push(None); // now has length n
            new_vertex_edges.push(None); // has length n-1 at end of loop
        }

        new_vertex_edges.push(None); // now has length n
        self.edges.push(new_vertex_edges); // now has length n
    }

    /// Get an edge connecting two vertices (given as indices).
    ///
    /// Panics if either vertex (index) don't exist.
    pub fn get_edge(&self, from: usize, to: usize) -> &Option<E> {
        &self.edges[from][to]
    }

    /// Get an edge connecting two vertices (given as indices).
    ///
    /// Returns `Ok` if both indices exist, otherwise returns a `GraphError`.
    /// The `Option` wrapped in the `Result` is `None` when both vertices exist
    /// but there is no edge connecting them.
    pub fn get_edge_checked(&self, from: usize, to: usize) -> Result<&Option<E>, GraphError> {
        if let Some(vertex_edges) = self.edges.get(from) {
            if let Some(opt_e) = vertex_edges.get(to) {
                return Ok(opt_e);
            } else {
                return Err(GraphError::IndexOutOfBounds(to));
            }
        }
        return Err(GraphError::IndexOutOfBounds(from));
    }

    /// Set the value of an edge connecting two vertices (given as indices).
    ///
    /// Panics if either vertex (index) don't exist.
    pub fn set_edge(&mut self, from: usize, to: usize, e: E) {
        self.edges[from][to] = Some(e);
    }

    /// Set the value of an edge connecting two vertices (given as indices).
    ///
    /// Returns `None` if either index doesn't exist, else `Some(())`.
    pub fn set_edge_checked(&mut self, from: usize, to: usize, e: E) -> Result<(), GraphError> {
        if let Some(vertex_edges) = self.edges.get_mut(from) {
            if to < vertex_edges.len() {
                vertex_edges[to] = Some(e);
                return Ok(());
            } else {
                return Err(GraphError::IndexOutOfBounds(to));
            }
        }
        Err(GraphError::IndexOutOfBounds(from))
    }

    /// Get the edges that travel from a vertex (given as an index) to other
    /// vertices.
    ///
    /// Panics if the vertex (index) doesn't exist.
    pub fn get_outgoing_edges(&self, from: usize) -> Vec<&E> {
        let mut res = vec![];
        for opt_edge in &self.edges[from] {
            if let Some(e) = opt_edge {
                res.push(e);
            }
        }
        res
    }

    /// Get the edges that travel from a vertex (given as an index) to other
    /// vertices.
    ///
    /// Returns `None` if the vertex (index) doesn't exist.
    pub fn get_outgoing_edges_checked(&self, from: usize) -> Result<Vec<&E>, GraphError> {
        if from < self.edges.len() {
            return Ok(self.get_outgoing_edges(from));
        }
        Err(GraphError::IndexOutOfBounds(from))
    }

    //
}

#[cfg(test)]
mod tests {
    use crate::graph::index::DenseIndexGraph;

    #[test]
    fn basic_graph_test() {
        let mut g: DenseIndexGraph<i8> = DenseIndexGraph::new();

        g.reserve(4);

        for _ in 0..4 {
            g.add_vertex();
        }

        g.set_edge(0, 1, 5);
        g.set_edge(1, 2, 5);
        g.set_edge(0, 3, 2);
        g.set_edge(3, 2, 2);

        let empty: Vec<&i8> = vec![];
        assert!(g.get_outgoing_edges(0) == vec![&5, &2]);
        assert!(g.get_outgoing_edges(1) == vec![&5]);
        assert!(g.get_outgoing_edges(2) == empty);
        assert!(g.get_outgoing_edges(3) == vec![&2]);
    }
}
