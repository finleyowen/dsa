//! Error module

use std::{error::Error, fmt::Display};

/// Defines the errors that can occur when working with the graphs provided in
/// this crate.
#[derive(Debug)]
pub enum GraphError {
    /// The error that occurs when the user tries to access an index that is out
    /// of bounds.
    IndexOutOfBounds(usize),
}

impl Display for GraphError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::IndexOutOfBounds(i) => write!(f, "Index {i} out of bounds!"),
        }
    }
}

impl Error for GraphError {}
