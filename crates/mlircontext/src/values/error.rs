//! An error of the IR's values, moved from mlirformat by `scripts/restructure/mlircontext_values.py`

use alloc::format;
use alloc::string::String;
use core::fmt;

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

impl serde::ser::Error for Error {
    #[inline]
    fn custom<T: fmt::Display>(msg: T) -> Self {
        Self(format!("{msg}"))
    }
}

impl serde::de::Error for Error {
    #[inline]
    fn custom<T: fmt::Display>(msg: T) -> Self {
        Self(format!("{msg}"))
    }
}
