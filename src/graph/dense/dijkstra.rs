//! Dijkstra module

use std::fmt::Debug;

use crate::{
    graph::dense::indexed::IndexedDenseGraph,
    num::{Num, add_if, gt},
    priority::PriorityQueue,
};

struct PriorityItem<E: Num>(usize, Option<E>);

impl<E: Num> PartialEq for PriorityItem<E> {
    fn eq(&self, other: &Self) -> bool {
        return self.0 == other.0 && self.1 == other.1;
    }
}

impl<E: Num> PartialOrd for PriorityItem<E> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        if let Some(cmp) = self.1.partial_cmp(&other.1) {
            return Some(cmp.reverse());
        }
        None
    }
}

impl<E: Num + Debug> IndexedDenseGraph<E> {
    pub fn dijkstra(&self, index: usize) -> (Vec<Option<E>>, Vec<Option<usize>>) {
        let n = self.get_num_vertices();

        let mut dist: Vec<Option<E>> = vec![None; n];
        let mut prev: Vec<Option<usize>> = vec![None; n];
        let mut pq: PriorityQueue<PriorityItem<E>> = PriorityQueue::new();

        let zero = Some(E::zero());

        pq.enq(PriorityItem(index, zero.clone()));
        dist[index] = zero;

        while !pq.is_empty() {
            let item = pq.deq().unwrap();
            let u = item.0;

            for v in self.get_outgoing_neighbours(u) {
                if v == index {
                    continue;
                }

                let cur = &dist[v];
                let alt = add_if(&dist[u], self.get_edge(u, v));
                if gt(cur, &alt) {
                    // cur > alt => alt is better
                    dist[v] = alt.clone();
                    prev[v] = Some(u);
                    if !pq.update(|item| item.0 == v, PriorityItem(v, alt.clone())) {
                        pq.enq(PriorityItem(v, alt));
                    }
                }
            }
        }

        (dist, prev)
    }
}

#[cfg(test)]
mod tests {
    use crate::graph::dense::indexed::IndexedDenseGraph;

    #[test]
    fn dijkstra_test() {
        let mut g: IndexedDenseGraph<u8> = IndexedDenseGraph::new();

        for _ in 0..4 {
            g.add_vertex();
        }

        g.set_edge(0, 1, 10);
        g.set_edge(0, 2, 1);
        g.set_edge(0, 3, 3);
        g.set_edge(2, 1, 3);
        g.set_edge(3, 1, 1);

        let (dist, _prev) = g.dijkstra(0);

        assert!(dist[0] == Some(0));
        assert!(dist[1] == Some(4));
        assert!(dist[2] == Some(1));
        assert!(dist[3] == Some(3));
    }
}
