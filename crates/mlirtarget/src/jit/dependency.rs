//! 依赖记录：某个前提变了，依赖它的代码就要失效

use alloc::string::String;

use super::CodeId;

/// `code` 的正确性依赖 `on`（同 HotSpot nmethod dependencies、Graal Assumptions）；
/// [`CodeCache::invalidate`](crate::CodeCache::invalidate) 时把依赖它的代码全部转为 `NotEntrant`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dependency {
    pub(crate) code: CodeId,
    pub(crate) on: DependsOn,
}

impl Dependency {
    /// `code` 的正确性依赖 `on`
    pub fn new(code: CodeId, on: DependsOn) -> Self {
        Self { code, on }
    }
}

/// 依赖的前提
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum DependsOn {
    /// 符号的地址（外部符号重绑定、REPL 式重定义）
    Symbol(String),
    /// 某块代码的版本（被调函数重编换层时失效）
    Code(CodeId),
    /// 使用者自定义的前提，编号由使用者定（形状、类型版本、全局变量版本等）
    Premise(u64),
}
