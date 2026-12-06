//! pass 失败时的错误。

use core::fmt;

/// pass 失败：哪个 pass、为什么
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PassError {
    pass: String,
    message: String,
}

impl PassError {
    /// pass `pass` 失败，原因 `message`
    pub fn new(pass: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            pass: pass.into(),
            message: message.into(),
        }
    }

    /// 失败的 pass 名
    pub fn pass(&self) -> &str {
        &self.pass
    }

    /// 失败原因
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for PassError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.pass, self.message)
    }
}

impl std::error::Error for PassError {}
