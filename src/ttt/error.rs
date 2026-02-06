use std::fmt;

/// Custom error type for Tic Tac Toe game operations
#[derive(Debug, Clone, PartialEq)]
pub enum TicTacToeError {
    /// The index is out of bounds (must be 0-8)
    IndexOutOfBounds(usize),
    /// The square at the given index is already occupied
    SquareOccupied(usize),
    /// Invalid input provided
    InvalidInput(String),
}

impl fmt::Display for TicTacToeError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TicTacToeError::IndexOutOfBounds(index) => {
                write!(f, "Index {} is out of bounds. Must be between 0 and 8", index)
            }
            TicTacToeError::SquareOccupied(index) => {
                write!(f, "Square {} is already occupied", index)
            }
            TicTacToeError::InvalidInput(msg) => {
                write!(f, "Invalid input: {}", msg)
            }
        }
    }
}

impl std::error::Error for TicTacToeError {}
