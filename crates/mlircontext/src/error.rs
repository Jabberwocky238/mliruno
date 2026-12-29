//! An error of the IR's values, moved from mlirformat by `scripts/restructure/mlircontext_values.py`

use alloc::string::String;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct Error(pub String);

impl From<&str> for Error {
    #[inline]
    fn from(s: &str) -> Self {
        Self(s.into())
    }
}

impl From<String> for Error {
    #[inline]
    fn from(s: String) -> Self {
        Self(s)
    }
}
