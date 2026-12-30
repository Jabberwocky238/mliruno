//! `Pass` trait 与 pass 运行时可用的上下文。


use functable::Executor;
use mlircontext::{Context, OpId};
use mlircontext::StaticSingleAssignment;
use mlirformat::Dialects;

use crate::{Behaviors, PassError};

/// pass 运行时共享的只读环境：`Context`（类型 / 属性、trait 位图）、已注册的方言与整条流水线共用的行为表
#[derive(Clone, Copy)]
pub struct PassCx<'c> {
    ctx: &'c Context,
    dialects: &'c Dialects,
    behaviors: &'c Behaviors,
}

impl<'c> PassCx<'c> {
    pub fn new(ctx: &'c Context, dialects: &'c Dialects, behaviors: &'c Behaviors) -> Self {
        Self { ctx, dialects, behaviors }
    }

    pub fn ctx(&self) -> &'c Context {
        self.ctx
    }

    pub fn dialects(&self) -> &'c Dialects {
        self.dialects
    }

    /// 行为表：按 [`Self::dialects`] 建的那一份
    pub fn behaviors(&self) -> &'c Behaviors {
        self.behaviors
    }
}

/// 一个 pass：在一个 op（及其内部）上做变换。会被多个线程同时调用（各自处理不同的 op），所以要 `Send + Sync`。
///
/// `E` 是执行器的类型：放在 trait 上，`dyn Pass<E>` 才成立
pub trait Pass<E: Executor + Sync>: Send + Sync {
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

    /// 只改各个函数（隔离的子 op）内部，函数之间互不依赖：管线里相邻的这类 pass 合成一组，每个函数只借出一次、
    /// 在子 IR 里依次跑完整组再归还（同 LLVM 的 function pass manager；借出 / 归还的代价不随 pass 数成倍）。
    /// 可以把函数本身原位换成新 op（在它前面建、再删掉它）或删掉它：组里后面的 pass 跑在新 op 上、删掉时不再跑
    fn per_function(&self) -> bool {
        false
    }

    /// 跑在子 op（如 `func.func`）上时还要只读地查外层（所在模块顶层）的符号，如 shard-partition 查 `shard.grid`：
    /// 嵌套管线对这类 pass 不把子 op 借出成独立的 IR 并行跑，在原处依次运行（借出的 IR 看不到外层）
    fn reads_outer_symbols(&self) -> bool {
        false
    }

    /// 成组按函数跑完模块里各个隔离的子 op 之后，在模块 `op` 上只处理顶层（不进入那些子 op）；缺省什么都不做。
    /// 也会处理模块顶层 op 的按函数 pass（如 cse 删顶层没人用的常量）实现它
    fn run_top(&self, _: (&E, PassCx<'_>), _ssa: &mut StaticSingleAssignment<'_>, _op: OpId) -> Result<(), PassError> {
        Ok(())
    }

    /// 在 `ssa` 中的 `op` 上运行；需要并行时把子任务交给执行器
    fn run(&self, exec: (&E, PassCx<'_>), ssa: &mut StaticSingleAssignment<'_>, op: OpId) -> Result<(), PassError>;
}
