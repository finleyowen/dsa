//! Breadth-first search module
//!
//! Implements breadth-first search over a dense indexed graph

use crate::{graph::dense::indexed::IndexedDenseGraph, num::Num, queue::Queue};

impl<E: Num> IndexedDenseGraph<E> {
    /// Performs iterative breadth-first search over the graph starting at the
    /// vertex (index) `start`.
    ///
    /// Returns an array indicating the order in which the algorithm visited each
    /// vertex.
    ///
    /// If the graph is fully connected, all values in the visited array will be
    /// `Some`. Otherwise, the visited array will contain `None` in all the
    /// indices whose corresponding vertices cannot be reached from the starting
    /// vertex.
    ///
    /// If the element in position `0` in the array `Some`, it contains the
    /// the number of other vertices the algorithm visited before vertex `0`.
    pub fn bfs_it(&self, start: usize) -> Vec<Option<usize>> {
        let n = self.get_num_vertices();

        let mut q: Queue<usize> = Queue::new();
        let mut visited: Vec<Option<usize>> = vec![None; n];

        let mut order: usize = 0;

        q.enq(start);
        visited[start] = Some(order);

        while !q.is_empty() {
            let v = q.deq().unwrap(); // !q.is_empty() => q.deq() is Some

            for u in self.get_outgoing_neighbours(v) {
                if visited[u].is_none() {
                    order += 1;
                    visited[u] = Some(order);
                    q.enq(u);
                }
            }
        }

        visited
    }
}

#[cfg(test)]
mod tests {
    use crate::graph::dense::indexed::IndexedDenseGraph;

    #[test]
    fn bfs_test() {
        let mut g: IndexedDenseGraph<u8> = IndexedDenseGraph::new();

        for _ in 0..10 {
            g.add_vertex();
        }

        g.set_edge(0, 1, 5);
        g.set_edge(0, 2, 5);
        g.set_edge(0, 3, 5);
        g.set_edge(1, 4, 5);
        g.set_edge(2, 5, 5);
        g.set_edge(3, 6, 5);
        g.set_edge(4, 7, 5);
        g.set_edge(5, 8, 5);
        g.set_edge(6, 9, 5);

        let visited = g.bfs_it(0);
        // expected values are just 0..9

        for i in 0..9 {
            assert!(visited[i] == Some(i));
        }
    }
}
