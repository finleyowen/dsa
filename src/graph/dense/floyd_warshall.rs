//! Floyd-Warshall module
//!
//! Implements Floyd and Warshall's all pairs shortest path algorithm on an
//! indexed dense graph

use std::fmt::Debug;

use crate::{graph::dense::indexed::IndexedDenseGraph, num::Num};

/// Returns the sum of two edges only if they both not exist, otherwise
/// returns `None`.
fn add_if<E: Num>(a: &Option<E>, b: &Option<E>) -> Option<E> {
    if let Some(a_val) = a {
        if let Some(b_val) = b {
            // a and b both exist
            return Some(a_val.clone() + b_val.clone());
        }
    }
    None
}

/// Returns the minimum of two edges if they both exist, the edge that exists
/// if only one edge exists, otherwise `None`.
fn min_if<E: Num>(a: &Option<E>, b: &Option<E>) -> Option<E> {
    if let Some(a_val) = &a {
        if let Some(b_val) = &b {
            if a_val < b_val {
                // a < b
                return a.clone();
            } else {
                // b < a
                return b.clone();
            }
        }
        // a exists, b doesn't
        return a.clone();
    }
    // a doesn't exist, b may or may not
    return b.clone();
}

impl<E: Num + Debug> IndexedDenseGraph<E> {
    /// Runs Floyd and Warshall's all pairs shortest path algorithm over the
    /// graph.
    ///
    /// Returns a matrix indicating the length of all shortest paths in the
    /// graph.
    pub fn floyd_warshall(&self) -> Vec<Vec<Option<E>>> {
        let n = self.get_num_vertices();
        let mut a: Vec<Vec<Option<E>>> = self.clone_edges();

        for k in 0..n {
            for i in 0..n {
                for j in 0..n {
                    if i == j || j == k || i == k {
                        continue;
                    }
                    a[i][j] = min_if(&a[i][j], &add_if(&a[i][k], &a[k][j]));
                }
            }
        }

        a
    }
}

#[cfg(test)]
mod tests {
    use crate::graph::dense::indexed::IndexedDenseGraph;

    #[test]
    fn floyd_warshall_test() {
        let mut g: IndexedDenseGraph<u8> = IndexedDenseGraph::new();

        for _ in 0..4 {
            g.add_vertex();
        }

        g.set_edge(0, 1, 3);
        g.set_edge(0, 3, 7);
        g.set_edge(1, 0, 8);
        g.set_edge(1, 2, 2);
        g.set_edge(2, 0, 5);
        g.set_edge(2, 3, 1);
        g.set_edge(3, 0, 2);

        let fw_out = g.floyd_warshall();
        let fw_expected: Vec<Vec<Option<u8>>> = vec![
            vec![None, Some(3), Some(5), Some(6)],
            vec![Some(5), None, Some(2), Some(3)],
            vec![Some(3), Some(6), None, Some(1)],
            vec![Some(2), Some(5), Some(7), None],
        ];

        assert!(fw_out == fw_expected);
    }
}
