//! Queue module
//!
//! Defines a queue data structure implemented as a simple wrapper around Rust's
//! `std::collections::LinkedList`.

use std::collections::LinkedList;

/// Queue data structure.
///
/// Implemented as a simple wrapper around Rust's `std::collections::LinkedList`.
pub struct Queue<T> {
    ls: LinkedList<T>,
}

impl<T> Queue<T> {
    /// Create a new empty queue.
    pub fn new() -> Self {
        Self {
            ls: LinkedList::new(),
        }
    }

    /// Add an element to the end of the queue.
    pub fn enq(&mut self, elt: T) {
        self.ls.push_back(elt);
    }

    /// Remove an element from the front of the queue if it isn't empty,
    /// returning the element.
    pub fn deq(&mut self) -> Option<T> {
        self.ls.pop_front()
    }

    /// Returns a boolean indicating whether the queue is empty.
    pub fn is_empty(&self) -> bool {
        return self.ls.is_empty();
    }
}
