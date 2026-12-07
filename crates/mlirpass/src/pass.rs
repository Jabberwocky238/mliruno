//! `Pass` trait 与 pass 运行时可用的上下文。

use mlircontext::{Context, OpId};
use mlirformat::{Dialects, SsaCfg};

use mlirformat::Exec;

use crate::PassError;

/// pass 运行时共享的只读环境：`Context`（类型 / 属性、trait 位图）与已注册的方言
#[derive(Clone, Copy)]
pub struct PassCx<'c> {
    ctx: &'c Context,
    dialects: &'c Dialects,
}

impl<'c> PassCx<'c> {
    pub fn new(ctx: &'c Context, dialects: &'c Dialects) -> Self {
        Self { ctx, dialects }
    }

    pub fn ctx(&self) -> &'c Context {
        self.ctx
    }

    pub fn dialects(&self) -> &'c Dialects {
        self.dialects
    }
}

/// 一个 pass：在一个 op（及其内部）上做变换。会被多个线程同时调用（各自处理不同的 op），所以要 `Send + Sync`。
pub trait Pass: Send + Sync {
    /// pass 名（报错、流水线描述用）
    fn name(&self) -> &str;

    /// 只能跑在这个完整名字的 op 上（如 `"func.func"`）；`None` 为任意 op
    fn anchor(&self) -> Option<&str> {
        None
    }

    /// 要跑在符号表（`builtin.module` 一类）上，如 inline、symbol-dce。输入顶层没有外层 module 时（同 mlir-opt 的
    /// 隐式 module），入口 [`PassManager::run`](crate::PassManager::run) 临时把顶层的 op 套进一个 `builtin.module`
    /// 再跑，跑完拆掉
    fn needs_symbol_table(&self) -> bool {
        false
    }

    /// 在 `ssa` 中的 `op` 上运行；需要并行时把子任务交给 `exec`
    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, exec: &dyn Exec) -> Result<(), PassError>;
}
