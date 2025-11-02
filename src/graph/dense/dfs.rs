use crate::graph::dense::indexed::IndexedDenseGraph;
use crate::num::Num;

impl<E: Num> IndexedDenseGraph<E> {
    /// Perform a recursive depth-first-search on the graph. Returns an array
    /// indicating the order in which nodes were visited by the search.
    pub fn dfs_rec(&self, start: usize) -> Vec<Option<usize>> {
        let n = self.get_num_vertices();
        let mut visited: Vec<Option<usize>> = vec![None; n];
        let mut order: usize = 0;

        self.dfs_visit_rec(start, &mut visited, &mut order);

        visited
    }

    // visit nodes recursively
    fn dfs_visit_rec(&self, index: usize, visited: &mut Vec<Option<usize>>, order: &mut usize) {
        visited[index] = Some(*order);

        for neighbour in self.get_outgoing_neighbours(index) {
            *order += 1;
            if visited[neighbour].is_none() {
                self.dfs_visit_rec(neighbour, visited, order);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::graph::dense::indexed::IndexedDenseGraph;

    #[test]
    pub fn dfs_test() {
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

        let visited = g.dfs_rec(0);
        let expected_visited = vec![0, 1, 4, 7, 2, 5, 8, 3, 6, 9];

        for i in 0..9 {
            assert!(visited[i] == Some(expected_visited[i]));
        }
    }
}
