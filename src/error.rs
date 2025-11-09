use std::fmt;
use crate::error::CryptError::FileTruncateError;

#[derive(Debug)]
pub enum CryptError {
    FileTruncateError{path: String},
    FileWriteError{path: String},
    FileOpenError{path: String},
    FileParseError{path: String},
    UserInputError,
    PasswordMismatch,
}

impl fmt::Display for CryptError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            FileTruncateError {path} => write!(f, "File truncate error: {}", path),
            CryptError::FileWriteError {path}=> write!(f, "File write error: {}", path),
            CryptError::FileOpenError {path} => write!(f, "File open error: {}", path),
            CryptError::FileParseError {path} => write!(f, "File parse error: {}", path),
            CryptError::UserInputError => write!(f, "Failed to read user password."),
            CryptError::PasswordMismatch => write!(f, "Entered passwords do not match."),
        }
    }
}