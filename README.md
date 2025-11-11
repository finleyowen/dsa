# Data Structures and Algorithms

A collection of generic data structures and algorithms written in idiomatic Rust.

Inspired by the content of COMP20003: Algorithms and Data Structures at UoM.

**Note:** Generally, data structures/algorithms are implemented in Rust's standard library haven't been re-implemented in this library. For example, the `dsa::queue::Queue<T>` struct is just a wrapper around the Rust's `std::collections::LinkedList<T>` struct. The exception is the `dsa::priority::PriorityQueue<T>` struct, which has been implemented from scratch since Rust's `std::collections::MinHeap<T>` doesn't provide an efficient method to update priorities, which is needed for Dijkstra's algorithm.
