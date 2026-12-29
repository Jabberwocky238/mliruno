//! 一个模块的输入

use alloc::vec::Vec;

use mlircontext::{BlockId, Context, OpId, StaticSingleAssignment};
use mlirformat::Dialects;
use mlirformat::dialects::builtin::ModuleOp;

/// 一个模块的输入：方言、上下文、IR 与模块体（模块的块，或 `ssa.cfg().top()`）
#[derive(Clone, Copy)]
pub struct Module<'i, 'a> {
    pub(crate) dialects: &'i Dialects,
    pub(crate) ctx: &'i Context,
    pub(crate) ssa: &'i StaticSingleAssignment<'a>,
    pub(crate) body: BlockId,
}

impl<'i, 'a> Module<'i, 'a> {
    /// 模块 `body`（模块的块，或 `ssa.cfg().top()`）：方言集 `dialects`、上下文 `ctx`、IR `ssa`
    pub fn new(dialects: &'i Dialects, ctx: &'i Context, ssa: &'i StaticSingleAssignment<'a>, body: BlockId) -> Self {
        Self { dialects, ctx, ssa, body }
    }
}

impl Module<'_, '_> {
    /// 模块里的 op：嵌套的 `builtin.module` 展开（它本身不在内），外层的在前
    pub(crate) fn ops(&self) -> Vec<OpId> {
        let ssa = self.ssa;
        let mut ops = Vec::new();
        let mut stack = alloc::vec![self.body];
        while let Some(b) = stack.pop() {
            for op in ssa.block(b).ops() {
                if ssa.op(op).is::<ModuleOp>() {
                    stack.extend(ssa.op(op).regions().iter().flat_map(|&r| ssa.region(r).blocks().iter().copied()));
                } else {
                    ops.push(op);
                }
            }
        }
        ops
    }
}
