//! pass 失败时的错误。

use core::fmt;

use mlircontext::OpId;

/// pass 失败：哪个 pass、为什么，出错的 op（知道时；工具经它的源位置报行列）
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PassError {
    pass: String,
    message: String,
    op: Option<OpId>,
}

impl PassError {
    /// pass `pass` 失败，原因 `message`
    pub fn new(pass: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            pass: pass.into(),
            message: message.into(),
            op: None,
        }
    }

    /// 错误出在 op `op` 上
    pub fn at(mut self, op: OpId) -> Self {
        self.op = Some(op);
        self
    }

    /// 出错的 op
    pub fn op(&self) -> Option<OpId> {
        self.op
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
