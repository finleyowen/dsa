use std::{error::Error, fmt::Display};

#[derive(Debug)]
pub enum GraphError {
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
