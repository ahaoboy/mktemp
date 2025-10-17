use std::fmt;
use std::io;

#[derive(Debug)]
pub enum MktempError {
    InvalidTemplate(String),
    InvalidSuffix(String),
    InvalidPath(String),
    CreateFailed(io::Error),
    TooManyAttempts,
}

impl fmt::Display for MktempError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MktempError::InvalidTemplate(msg) => write!(f, "Invalid template: {}", msg),
            MktempError::InvalidSuffix(msg) => write!(f, "Invalid suffix: {}", msg),
            MktempError::InvalidPath(msg) => write!(f, "Invalid path: {}", msg),
            MktempError::CreateFailed(err) => {
                write!(f, "Failed to create temporary file/directory: {}", err)
            }
            MktempError::TooManyAttempts => write!(
                f,
                "Failed to create unique temporary file after maximum attempts"
            ),
        }
    }
}

impl std::error::Error for MktempError {}

impl From<io::Error> for MktempError {
    fn from(err: io::Error) -> Self {
        MktempError::CreateFailed(err)
    }
}
