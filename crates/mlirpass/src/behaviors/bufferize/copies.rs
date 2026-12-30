//! 给不原地的张量操作数插入拷贝（上游 `insertTensorCopies` 与 `resolveTensorOpOperandConflicts`）。

use crate::BufferizeError;
use alloc::vec::Vec;

use mlircontext::{OpId, ValueId, Context};
use mlirformat::Shaped;
use mlirformat::dialects::tensor;

use super::Bufferizer;

/// 一次插拷贝：对一个 op 解决冲突
pub(super) struct TensorCopies<'b, 'r, 's, 'a> {
    b: &'b mut Bufferizer<'r, 's, 'a>,
}

impl<'b, 'r, 's, 'a> TensorCopies<'b, 'r, 's, 'a> {
    pub(super) fn new(b: &'b mut Bufferizer<'r, 's, 'a>) -> Self {
        Self { b }
    }

    /// 不原地的操作数换成新分配（必要时拷贝）的张量；只别名一个结果、本身不写的，改为拷贝那个结果
    pub(super) fn resolve(&mut self, ctx: &Context, op: OpId) -> Result<(), BufferizeError> {
        let mut operands: Vec<(usize, bool)> = Vec::new();
        let mut values: Vec<(ValueId, bool)> = Vec::new();
        {
            let a = self.b.analysis();
            let ssa = a.ssa();
            for (i, &v) in ssa.op(op).operands().iter().enumerate() {
                let ty = ssa.value(v).ty();
                let Some(t) = Shaped::tensor(ty, ctx) else { continue };
                if a.in_place(op, i) {
                    continue;
                }
                if !t.rank().is_some() {
                    return Err(BufferizeError::from("copying of unranked tensors is not implemented"));
                }
                let aliases = a.aliases(ctx, op, i);
                let single = match aliases[..] {
                    [x] if ssa.value(x.value).defining_op() == Some(op) => Some(x.value),
                    _ => None,
                };
                match single {
                    Some(r) if !a.writes(op, i) && a.aliasing_operands(ctx, r).len() == 1 && Shaped::tensor(ssa.value(r).ty(), ctx).is_some_and(|t| t.rank().is_some()) => {
                        values.push((r, !a.can_omit_copy(ctx, op, i)));
                    }
                    _ => operands.push((i, !a.can_omit_copy(ctx, op, i))),
                }
            }
        }
        for (i, copy) in operands {
            let v = self.b.ssa().op(op).operands()[i];
            let new = self.b.allocate_tensor(ctx, v, copy, op)?;
            self.b.rw().set_operand(op, i, new);
        }
        for (v, copy) in values {
            let Some(next) = self.b.ssa().op(op).next() else { return Err(BufferizeError::from("op 后面没有 op")) };
            let new = self.b.allocate_tensor(ctx, v, copy, next)?;
            let made = self.b.ssa().value(new).defining_op();
            let uses = self.b.ssa().value(v).uses().to_vec();
            for u in uses {
                if Some(u.op) == made || self.b.ssa().op(u.op).is::<tensor::DimOp>() {
                    continue;
                }
                self.b.rw().set_operand(u.op, u.index as usize, new);
            }
        }
        Ok(())
    }
}
