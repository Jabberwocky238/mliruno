//! 本 crate 的错误类型。

use core::error::Error;
use core::fmt;

use crate::OpId;

/// 建不成借出、归还不了的原因
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LendError {
    /// 不能借出（条件见 [`ControlFlowGraph::lend`](crate::ControlFlowGraph::lend)）
    NotLendable { op: OpId, why: &'static str },
    /// 归还的不是从这里借出的，或顶层不止一个 op
    NotLent,
}

impl fmt::Display for LendError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LendError::NotLendable { why, .. } => write!(f, "这个 op 不能借出：{why}"),
            LendError::NotLent => f.write_str("不是从这里借出的"),
        }
    }
}

impl Error for LendError {}

/// op 结构体与要写回的 op 合不上
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mismatch {
    pub op: OpId,
    pub why: &'static str,
}

impl fmt::Display for Mismatch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "op 结构体与原来的 op 合不上：{}", self.why)
    }
}

impl Error for Mismatch {}
