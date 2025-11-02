//! Priority module
//!
//! Defines the `PriorityQueue` data structure implemented as a max heap.

/// Represents a priority queue implemented as a max heap.
#[derive(Debug)]
pub struct PriorityQueue<T> {
    heap: Vec<T>,
}

impl<T> PriorityQueue<T> {
    /// Create a new empty priority queue.
    pub fn new() -> Self {
        Self { heap: vec![] }
    }
}

impl<T: PartialOrd> PriorityQueue<T> {
    /// Insert an element into the queue.
    pub fn enq(&mut self, item: T) {
        // add new item to the array
        self.heap.push(item);

        // fix the heap
        self.upheap(self.heap.len() - 1);
    }

    // used to fix heap after insertion
    fn upheap(&mut self, mut index: usize) {
        assert!(index < self.heap.len());

        // while the child is greater than the parent
        while self.heap[index / 2] < self.heap[index] {
            self.heap.swap(index, index / 2);
            index = index / 2;
        }
    }

    /// Delete the highest-priority item from the queue.
    pub fn deq(&mut self) -> Option<T> {
        // length of the array
        let n = self.heap.len();

        // empty heap => nothing to return
        if n == 0 {
            return None;
        }

        // swap root and last element
        self.heap.swap(0, n - 1);

        // remove the last element (the former root) from the array
        let item = self.heap.remove(n - 1);

        // downheap starting at the new root (which probably breaks heap cond)
        self.downheap(0);

        // return the former root of the heap
        Some(item)
    }

    // used to fix heap after deletion
    fn downheap(&mut self, mut index: usize) {
        let n = self.heap.len();

        if index >= n {
            return;
        }

        // while the nods has children
        while index <= n / 2 {
            // indices of the children
            let left = 2 * index + 1;
            let right = 2 * index + 2;

            // the favourite child is the one with the highest priority
            let favourite_child = if right >= n {
                left
            } else if self.heap[left] > self.heap[right] {
                left
            } else {
                right
            };

            if favourite_child >= n {
                return;
            }

            if self.heap[index] >= self.heap[favourite_child] {
                return; // heap fixed!
            }

            // function still running => heap not fixed yet => swap and continue
            self.heap.swap(index, favourite_child);
            index = favourite_child;
        }
    }

    /// Update the priority of an item in the queue.
    ///
    /// Returns a boolean indicating whether the update was successful. Will
    /// return `false` if no items in the queue match the predicate.
    pub fn update<F>(&mut self, predicate: F, new: T) -> bool
    where
        F: Fn(&T) -> bool,
    {
        if let Some(index) = self.heap.iter().position(predicate) {
            self.heap[index] = new;
            self.upheap(index);
            self.downheap(index);
            return true;
        }
        false
    }

    /// Returns a boolean indicating whether the queue is empty.
    pub fn is_empty(&self) -> bool {
        self.heap.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use crate::priority::PriorityQueue;

    // only used for testing
    impl<T: PartialOrd> PriorityQueue<T> {
        fn get_heap(&self) -> &Vec<T> {
            return &self.heap;
        }
    }

    // test enq and deq together
    #[test]
    fn pq_test() {
        let mut pq: PriorityQueue<u8> = PriorityQueue::new();

        pq.enq(5);
        pq.enq(6);
        pq.enq(4);
        pq.enq(2);

        assert!(pq.deq().unwrap() == 6);
        assert!(pq.deq().unwrap() == 5);
        assert!(pq.deq().unwrap() == 4);
        assert!(pq.deq().unwrap() == 2);
        assert!(pq.deq().is_none());
    }

    // test enq
    #[test]
    fn enq_test() {
        let mut pq: PriorityQueue<u8> = PriorityQueue::new();

        pq.enq(1);
        pq.enq(2);
        pq.enq(3);

        let heap = pq.get_heap();
        assert!(heap[0] == 3); // root node
        assert!(heap[1] == 2); // root node
        assert!(heap[2] == 1); // root node
    }

    // test deq
    #[test]
    fn deq_test() {
        let mut pq: PriorityQueue<u8> = PriorityQueue {
            heap: vec![10, 2, 5, 1, 0, 4, 3],
        };

        assert!(pq.deq().unwrap() == 10);
        assert!(pq.deq().unwrap() == 5);
        assert!(pq.deq().unwrap() == 4);
        assert!(pq.deq().unwrap() == 3);
        assert!(pq.deq().unwrap() == 2);
        assert!(pq.deq().unwrap() == 1);
        assert!(pq.deq().unwrap() == 0);
        assert!(pq.deq().is_none());
    }
}
