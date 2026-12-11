//! pass 失败时的错误。

use core::fmt;

use mlircontext::OpId;

/// pass 失败：哪个 pass、为什么，出错的 op（知道时；工具经它的源位置报行列）。
///
/// 同 MLIR，一次失败可以报几条错误（如缓冲化：先报原因，再在 op 上报 "failed to bufferize op"），
/// 按报出的先后存放；第一条是主要的
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PassError {
    pass: String,
    /// （出错的 op，原因），至少一条
    errors: Vec<(Option<OpId>, String)>,
}

impl PassError {
    /// pass `pass` 失败，原因 `message`
    pub fn new(pass: impl Into<String>, message: impl Into<String>) -> Self {
        Self { pass: pass.into(), errors: vec![(None, message.into())] }
    }

    /// 错误出在 op `op` 上（最近报的那一条）
    pub fn at(mut self, op: OpId) -> Self {
        if let Some(e) = self.errors.last_mut() {
            e.0 = Some(op);
        }
        self
    }

    /// 还没指向 op 时指向 op `op`（最近报的那一条；里层先知道的 op 离原因更近）
    pub fn or_at(mut self, op: OpId) -> Self {
        if let Some(e) = self.errors.last_mut() {
            e.0.get_or_insert(op);
        }
        self
    }

    /// 再报一条错误
    pub fn also(mut self, op: Option<OpId>, message: impl Into<String>) -> Self {
        self.errors.push((op, message.into()));
        self
    }

    /// 出错的 op（第一条）
    pub fn op(&self) -> Option<OpId> {
        self.errors.first().and_then(|e| e.0)
    }

    /// 报出的各条错误：（出错的 op，原因）
    pub fn errors(&self) -> &[(Option<OpId>, String)] {
        &self.errors
    }

    /// 失败的 pass 名
    pub fn pass(&self) -> &str {
        &self.pass
    }

    /// 失败原因（第一条）
    pub fn message(&self) -> &str {
        self.errors.first().map_or("", |e| e.1.as_str())
    }
}

/// `pass: 原因`；几条时用 `; ` 连起来
impl fmt::Display for PassError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: ", self.pass)?;
        for (i, (_, m)) in self.errors.iter().enumerate() {
            if i > 0 {
                f.write_str("; ")?;
            }
            f.write_str(m)?;
        }
        Ok(())
    }
}

impl std::error::Error for PassError {}
