//! 缓冲化（分析与改写）失败的原因。

use alloc::string::String;

use mlircontext::OpId;

/// 缓冲化失败：原因，以及原因出在哪个 op 上（知道时）。
///
/// 原因可以出在别的 op 上：如缓冲化 `scf.yield` 时要求 `scf.if` 结果的缓冲区类型，两个分支对不上，
/// 同 MLIR 报在 `scf.if` 上，"failed to bufferize op" 仍报在 `scf.yield` 上
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BufferizeError {
    op: Option<OpId>,
    message: String,
}

impl BufferizeError {
    /// 原因出在 `op` 上；已记下 op 的不改（最先知道的 op 离原因最近）
    pub fn at(mut self, op: OpId) -> Self {
        self.op.get_or_insert(op);
        self
    }

    /// 原因出在哪个 op 上
    pub fn op(&self) -> Option<OpId> {
        self.op
    }

    /// 原因；空为没有原因
    pub fn message(&self) -> &str {
        &self.message
    }

    /// 拆成（op，原因）
    pub fn into_parts(self) -> (Option<OpId>, String) {
        (self.op, self.message)
    }
}

impl From<String> for BufferizeError {
    fn from(message: String) -> Self {
        Self { op: None, message }
    }
}

impl From<&str> for BufferizeError {
    fn from(message: &str) -> Self {
        Self { op: None, message: String::from(message) }
    }
}
