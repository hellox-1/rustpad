use std::error::Error;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BufferError {
    InvalidOffset { offset: usize, len: usize },
    InvalidRange { start: usize, end: usize },
    InvalidPosition { line: usize, column: usize },
}

impl fmt::Display for BufferError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidOffset { offset, len } => {
                write!(
                    f,
                    "character offset {offset} is outside document length {len}"
                )
            }
            Self::InvalidRange { start, end } => {
                write!(f, "invalid character range {start}..{end}")
            }
            Self::InvalidPosition { line, column } => {
                write!(f, "invalid document position ({line}, {column})")
            }
        }
    }
}

impl Error for BufferError {}
