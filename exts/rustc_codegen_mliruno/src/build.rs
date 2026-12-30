//! 直接建 op（R39）：一个 CGU 的模块（[`ModuleIr`]）与从它派生的各部分（[`Built`]：全局量、声明、各函数、入口包装）。
//! op 一律由调用点的 `llvm::XxxOp { .. }` 建。各部分在自己派生的图里建（函数可并行），最后按次序并回模块体
//! （[`Fork::fork`] / [`Fork::absorb`]）。

use mliruno::context::{At, BlockId, Context, ControlFlowGraph, Fork, Op, OpId, StaticSingleAssignment, Ty, ValueId};
use mliruno::format::Dialects;
use mliruno::format::dialects::builtin::{BuiltinDialect, ModuleOp};
use mliruno::format::dialects::llvm::LlvmDialect;

/// 一个 CGU 的模块：图（上下文在里面，随模块交给发射端）、`builtin.module` 及其体块
pub(crate) struct ModuleIr {
    pub(crate) cfg: ControlFlowGraph,
    pub(crate) module: OpId,
    body: BlockId,
}

impl ModuleIr {
    /// 只出 `.ll` 时用的方言；出目标文件时用目标机器的（[`crate::target::Machine::dialects`]）
    pub(crate) fn dialects() -> Dialects {
        let mut dialects = Dialects::new();
        dialects.add(BuiltinDialect::all());
        dialects.add(LlvmDialect::all());
        dialects
    }

    /// 空模块；`dialects` 在建图之前登记进它的上下文
    pub(crate) fn new(dialects: &Dialects) -> Self {
        let mut ctx = Context::new();
        dialects.declare(&mut ctx);
        let mut cfg = ControlFlowGraph::new(&ctx);
        let top = cfg.top();
        let module = cfg.create(ModuleOp::default().to_op(&ctx));
        cfg.op_mut(module).insert(At::End(top));
        let r = cfg.op(module).regions()[0];
        let body = cfg.region_mut(r).add_block();
        ModuleIr { cfg, module, body }
    }

    /// 派生一个空的部分：ids 与模块及其他部分不重
    pub(crate) fn part(&self) -> Built {
        Built { cfg: self.cfg.fork() }
    }

    /// 把一个部分的顶层 op 依次接到模块体末尾
    pub(crate) fn absorb(&mut self, exec: &impl functable::Executor, part: Built) {
        self.cfg.absorb(exec, part.cfg, self.body);
    }

    /// `--emit=llvm-ir`：按 custom 形式打印整个模块（同原来读入文本再打印的 `validate`）
    pub(crate) fn print(&mut self, exec: &(impl functable::Executor + Sync), dialects: &Dialects) -> String {
        let ctx = self.cfg.ctx().clone();
        dialects.print((exec, &ctx), &StaticSingleAssignment::new(&mut self.cfg), false)
    }
}

/// 模块的一个部分（全局量、声明、一个函数、入口包装）：从 [`ModuleIr::part`] 派生的图
pub(crate) struct Built {
    pub(crate) cfg: ControlFlowGraph,
}

impl Built {
    /// 在顶层末尾建一个 op；它的 region 都是空的
    pub(crate) fn top(&mut self, op: &impl Op) -> OpId {
        let top = self.cfg.top();
        self.at(At::End(top), op)
    }

    /// 在 `block` 末尾建一个 op，返回它的第一个结果
    pub(crate) fn push(&mut self, block: BlockId, op: &impl Op) -> Option<ValueId> {
        let op = self.at(At::End(block), op);
        self.cfg.op(op).results().first().copied()
    }

    /// 建 op；op 编号在 `Machine::object` 里整模块 `stamp_kinds` 时设
    pub(crate) fn at(&mut self, at: At, op: &impl Op) -> OpId {
        let op = op.to_op(self.cfg.ctx());
        let op = self.cfg.create(op);
        self.cfg.op_mut(op).insert(at);
        op
    }

    /// `block` 末尾加一个类型为 `ty` 的块参数
    pub(crate) fn arg(&mut self, block: BlockId, ty: Ty) -> ValueId {
        self.cfg.block_mut(block).add_arg(ty, None)
    }

    /// `op` 的第 `i` 个 region 里新加一个块
    pub(crate) fn add_block(&mut self, op: OpId, i: usize) -> BlockId {
        let r = self.cfg.op(op).regions()[i];
        self.cfg.region_mut(r).add_block()
    }
}
