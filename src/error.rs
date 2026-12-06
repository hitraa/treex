use std::fmt;
use std::io;

/// Unified error type for `treex`.
#[derive(Debug)]
pub enum TreexError {
    /// The target path does not exist or is not a directory.
    InvalidPath(String),
    /// A glob pattern could not be compiled.
    InvalidPattern(String),
    /// An underlying I/O failure.
    Io(io::Error),
}

impl fmt::Display for TreexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidPath(msg) => write!(f, "{msg}"),
            Self::InvalidPattern(msg) => write!(f, "invalid pattern: {msg}"),
            Self::Io(err) => write!(f, "I/O error: {err}"),
        }
    }
}

impl std::error::Error for TreexError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(err) => Some(err),
            _ => None,
        }
    }
}

impl From<io::Error> for TreexError {
    fn from(err: io::Error) -> Self {
        Self::Io(err)
    }
}
