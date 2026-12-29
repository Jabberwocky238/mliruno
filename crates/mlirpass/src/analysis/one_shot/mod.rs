//! 原地缓冲化分析（上游 `OneShotAnalysis` / `OneShotModuleBufferize`）：
//! - [`OneShotAnalyzer`]：一个 op 之内，各张量操作数能不能原地缓冲化；
//! - [`OneShotModule`]：跨函数，按调用次序逐个函数分析。
//!
//! 结果记进 [`OneShotState`](crate::OneShotState)。

mod analyzer;
mod module;

pub(crate) use analyzer::OneShotAnalyzer;
pub(crate) use module::OneShotModule;

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::OpId;

use crate::{Behaviors, BufferizeError, BufferizeOptions, BufferizeTable, PassError};

/// 分析用到的选项与行为表（由 pass 持有）
#[derive(Clone, Copy)]
pub(crate) struct OneShotConfig<'p> {
    pub(crate) options: &'p BufferizeOptions,
    pub(crate) table: &'p BufferizeTable,
    pub(crate) behaviors: &'p Behaviors,
}

/// 分析或缓冲化失败：报出的各条错误（出错的 op，知道时报错指向它；原因），同 MLIR 可以有几条
pub(crate) struct Failure {
    errors: Vec<(Option<OpId>, String)>,
}

impl Failure {
    pub(crate) fn at(op: OpId, message: String) -> Self {
        Self { errors: alloc::vec![(Some(op), message)] }
    }

    /// op `op` 的行为报的错：原因出在别的 op 上时指向那个 op
    pub(crate) fn caused(op: OpId, cause: BufferizeError) -> Self {
        let (at, message) = cause.into_parts();
        Self::at(at.unwrap_or(op), message)
    }

    /// 上游 `bufferizeOp` 的失败：先是原因（有的话；出在别的 op 上时指向那个 op），再在 op 上报 "failed to bufferize op"
    pub(crate) fn bufferize(op: OpId, name: &str, cause: BufferizeError) -> Self {
        let (at, cause) = cause.into_parts();
        if cause.is_empty() {
            return Self::at(op, format!("'{name}' failed to bufferize op"));
        }
        Self { errors: alloc::vec![(Some(at.unwrap_or(op)), cause), (Some(op), String::from("failed to bufferize op"))] }
    }

    /// pass `pass` 的错误
    pub(crate) fn pass_error(self, pass: &str) -> PassError {
        let mut errors = self.errors.into_iter();
        let (op, first) = errors.next().unwrap_or((None, String::new()));
        let e = PassError::new(pass, first);
        let e = match op {
            Some(o) => e.at(o),
            None => e,
        };
        errors.fold(e, |e, (op, m)| e.also(op, m))
    }
}

/// 缓冲化行为报的错：指向原因所在的 op（知道时）
impl From<BufferizeError> for Failure {
    fn from(e: BufferizeError) -> Self {
        Self { errors: alloc::vec![e.into_parts()] }
    }
}

/// 分析等不指向具体 op 的失败
impl From<String> for Failure {
    fn from(message: String) -> Self {
        Self { errors: alloc::vec![(None, message)] }
    }
}
