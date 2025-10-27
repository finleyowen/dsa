//! Heap module
//!
//! Defines the `Heap` data structure.

use crate::num::Num;

struct HeapNode<T, P: Num> {
    item: T,
    priority: P,
}

/// # Heap data structure
pub struct Heap<T, P: Num> {
    /// Nodes in the heap.
    nodes: Vec<HeapNode<T, P>>,
}

impl<T, P: Num> Heap<T, P> {
    /// Create a new empty heap.
    pub fn new() -> Self {
        Self { nodes: vec![] }
    }

    /// Reserve enough memory for at least `additional` nodes to be inserted to
    /// the heap.
    pub fn reserve(&mut self, additional: usize) {
        self.nodes.reserve(additional);
    }

    /// Push an item to the heap.
    pub fn push(&mut self, item: T, priority: P) {
        self.nodes.push(HeapNode { item, priority });
        self.upheap(self.nodes.len() - 1);
    }

    /// Pop the highest-priority item from the heap.
    pub fn pop(&mut self) -> Option<T> {
        let len = self.nodes.len();

        if len > 0 {
            self.nodes.swap(0, len - 1);
            let result = self.nodes.pop();
            self.downheap(0);
            if let Some(node) = result {
                return Some(node.item);
            }
            return None;
        }

        None
    }

    /// Peek the highest-priority item from the heap.
    pub fn peek(&self) -> Option<&T> {
        None
    }

    /// Fix the heap after an insertion.
    fn upheap(&mut self, mut i: usize) {
        while i > 0 {
            let j = (i - 1) / 2;
            if self.nodes[i].priority > self.nodes[j].priority {
                self.nodes.swap(i, j);
                i = j;
            } else {
                break;
            }
        }
    }

    /// Fix the heap after a deletion.
    fn downheap(&mut self, mut i: usize) {
        let n = self.nodes.len();
        loop {
            let left = 2 * i + 1;
            let right = 2 * i + 2;
            let mut largest = i;

            if left < n && self.nodes[left].priority > self.nodes[largest].priority {
                largest = left;
            }
            if right < n && self.nodes[right].priority > self.nodes[largest].priority {
                largest = right;
            }

            if largest != i {
                self.nodes.swap(i, largest);
                i = largest;
            } else {
                break;
            }
        }
    }

    //
}

impl<T: PartialEq, P: Num> Heap<T, P> {
    /// Update the priority of an item in the heap.
    pub fn update_priority(&mut self, item: &T, new_priority: P) {
        if let Some(i) = self.nodes.iter().position(|node| node.item == *item) {
            self.nodes[i].priority = new_priority;
            self.upheap(i);
            self.downheap(i);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::heap::Heap;

    #[test]
    fn basic_heap_test() {
        let mut heap: Heap<i8, i8> = Heap::new();

        heap.push(1, 10);
        heap.push(2, 5);
        heap.push(3, 15);

        heap.update_priority(&2, 20);

        assert!(heap.pop() == Some(2));
        assert!(heap.pop() == Some(3));
        assert!(heap.pop() == Some(1));
        assert!(heap.pop() == None);
    }
}
