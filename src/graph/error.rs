//! Graph error module

use std::{error::Error, fmt::Display};

/// Defines the errors that can occur when working with the graphs provided in
/// this crate.
#[derive(Debug)]
pub enum GraphError {
    /// The error that occurs when the user tries to access an index that is out
    /// of bounds.
    IndexOutOfBounds(usize),

    /// The error that occurs when the user tries to access a vertex in the
    /// graph but the vertex is not in the graph.
    VertexDoesNotExist,

    /// The error that occurs when the user tries to insert a vertex identical
    /// to one that's already in the graph
    VertexAlreadyExists,
}

impl Display for GraphError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::IndexOutOfBounds(i) => write!(f, "Index {i} out of bounds!"),
            Self::VertexDoesNotExist => write!(f, "Tried to access a vertex that does not exist!"),
            Self::VertexAlreadyExists => write!(f, "Tried to insert a vertex that already exists!"),
        }
    }
}

impl Error for GraphError {}
