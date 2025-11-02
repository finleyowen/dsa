//! Dense indexed graph module
//!
//! Defines graph types whose vertices are identified exclusively
//! by their indices in the edges array.

use crate::graph::error::GraphError;

/// A dense graph with weight and direction whose vertices are identified
/// exclusively by their indices in the edges array.
pub struct IndexedDenseGraph<E> {
    edges: Vec<Vec<Option<E>>>,
}

impl<E> IndexedDenseGraph<E> {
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

    /// Get the number of vertices in the graph.
    pub fn get_num_vertices(&self) -> usize {
        self.edges.len()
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
    /// Panics if either vertex (index) doesn't exist.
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
    /// Returns `Err` if either index doesn't exist, else `Some(())`.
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
    /// Returns `Err` if the vertex (index) doesn't exist.
    pub fn get_outgoing_edges_checked(&self, from: usize) -> Result<Vec<&E>, GraphError> {
        if from < self.edges.len() {
            return Ok(self.get_outgoing_edges(from));
        }
        Err(GraphError::IndexOutOfBounds(from))
    }

    /// Get the vertices (indices) connected to edges that travel from a given
    /// vertex (index).
    pub fn get_outgoing_neighbours(&self, from: usize) -> Vec<usize> {
        let mut res = vec![];

        for i in 0..self.get_num_vertices() {
            if self.get_edge(from, i).is_some() {
                res.push(i);
            }
        }

        res
    }

    //
}

impl<E: Clone> IndexedDenseGraph<E> {
    /// Clones the sub-arrays of the edges array. Performs a deep clone if 
    pub fn clone_edges(&self) -> Vec<Vec<Option<E>>> {
        let mut ret = vec![];
        ret.reserve_exact(self.get_num_vertices());

        for v_edges in &self.edges {
            ret.push(v_edges.clone());
        }

        ret
    }
}

#[cfg(test)]
mod tests {
    use crate::graph::dense::indexed::IndexedDenseGraph;

    #[test]
    fn basic_indexed_graph_test() {
        let mut g: IndexedDenseGraph<i8> = IndexedDenseGraph::new();

        g.reserve(4);

        for _ in 0..4 {
            g.add_vertex();
        }

        assert!(g.set_edge_checked(0, 1, 5).is_ok());
        assert!(g.set_edge_checked(1, 2, 5).is_ok());
        assert!(g.set_edge_checked(0, 3, 2).is_ok());
        assert!(g.set_edge_checked(3, 2, 2).is_ok());

        let empty: Vec<&i8> = vec![];
        assert!(g.get_outgoing_edges(0) == vec![&5, &2]);
        assert!(g.get_outgoing_edges(1) == vec![&5]);
        assert!(g.get_outgoing_edges(2) == empty);
        assert!(g.get_outgoing_edges(3) == vec![&2]);
    }
}
