//! 上游方言里条件可推测的 op（`ConditionallySpeculatable`，各自的 `getSpeculatability`）。
//! linalg 结构化 op 一族按 trait 位 `LinalgOp` 判断，不在这里登记。

use mlirformat::Shaped;
use mlircontext::{OpId, Context};
use mlirformat::dialects::{affine, arith, gpu, linalg, llvm, memref, scf, tensor, vector};

use super::{SpecCx, Speculatability, Speculate, SpeculateTable};

pub(super) fn register(t: &mut SpeculateTable) {
    t.on(|o: &arith::DivUI, cx, _| nonzero(cx, o.rhs));
    t.on(|o: &arith::CeilDivUI, cx, _| nonzero(cx, o.rhs));
    t.on(|o: &arith::RemUI, cx, _| nonzero(cx, o.rhs));
    t.on(|o: &llvm::UDivOp, cx, _| nonzero(cx, o.rhs));
    t.on(|o: &llvm::URemOp, cx, _| nonzero(cx, o.rhs));
    t.on(|o: &arith::DivSI, cx, _| nonzero_not_minus_one(cx, o.rhs));
    t.on(|o: &arith::CeilDivSI, cx, _| nonzero_not_minus_one(cx, o.rhs));
    t.on(|o: &llvm::SDivOp, cx, _| nonzero_not_minus_one(cx, o.rhs));
    // 除数也不能是 -1：x86 的 `idiv` 算 `INT_MIN rem -1` 同样触发异常（`llvm-licm` 的条件也是这样）
    t.on(|o: &llvm::SRemOp, cx, _| nonzero_not_minus_one(cx, o.rhs));
    // 取余不溢出：除数非零即可
    t.on(|o: &arith::RemSI, cx, _| nonzero(cx, o.rhs));
    t.on(|o: &memref::DimOp, cx, _| dim(cx.ssa().ctx(), cx, o.source, o.index));
    t.on(|o: &tensor::DimOp, cx, _| dim(cx.ssa().ctx(), cx, o.source, o.index));
    // 纯张量语义（不涉及 memref）的 vector 读写可推测
    t.on(|_: &vector::TransferReadOp, cx, id| Speculatability::when(cx.tensor_semantics(cx.ssa().ctx(), id)));
    t.on(|_: &vector::TransferWriteOp, cx, id| Speculatability::when(cx.tensor_semantics(cx.ssa().ctx(), id)));
    t.add::<affine::ForOp>().add::<scf::For>();
    t.add::<linalg::PackOp>().add::<linalg::UnPackOp>();
    t.add::<gpu::SubgroupBroadcastOp>();
}

// 除法与取余：除数是非零常量；有符号除法还不能是 -1（上游用整数范围分析，这里只认常量）

/// 无符号：除数非零
fn nonzero(cx: &SpecCx<'_, '_>, rhs: mlircontext::ValueId) -> Speculatability {
    let ctx = cx.ssa().ctx();
    Speculatability::when(cx.int(ctx, rhs).is_some_and(|n| n != 0))
}

/// 有符号除法：除数非零且不是 -1（`INT_MIN / -1` 溢出）
fn nonzero_not_minus_one(cx: &SpecCx<'_, '_>, rhs: mlircontext::ValueId) -> Speculatability {
    let ctx = cx.ssa().ctx();
    Speculatability::when(cx.int(ctx, rhs).is_some_and(|n| n != 0 && n != -1))
}

/// 步长为 1 的循环一定会结束：可递归推测
impl Speculate<'_> for affine::ForOp {
    fn speculatability(&self, cx: &SpecCx<'_, '_>, _: OpId) -> Speculatability {
        let ctx = cx.ssa().ctx();
        Speculatability::recursive_when(self.step_value(ctx) == 1)
    }
}

impl Speculate<'_> for scf::For {
    fn speculatability(&self, cx: &SpecCx<'_, '_>, _: OpId) -> Speculatability {
        let ctx = cx.ssa().ctx();
        Speculatability::recursive_when(cx.int(ctx, self.step) == Some(1))
    }
}

/// 下标是常量且小于有秩源的秩
fn dim(ctx: &Context, cx: &SpecCx<'_, '_>, source: mlircontext::ValueId, index: mlircontext::ValueId) -> Speculatability {
    let rank = Shaped::of(cx.ssa().value(source).ty(), ctx).and_then(|s| s.shape).map(<[_]>::len);
    Speculatability::when(matches!((cx.int(ctx, index), rank), (Some(i), Some(r)) if i >= 0 && (i as usize) < r))
}

/// 纯张量语义，且带填充值、或分块都是常量且形状全静态
impl Speculate<'_> for linalg::PackOp {
    fn speculatability(&self, cx: &SpecCx<'_, '_>, o: OpId) -> Speculatability {
        let ctx = cx.ssa().ctx();
        Speculatability::when(cx.tensor_semantics(ctx, o) && (self.padding_value.len() == 1 || (self.inner_tiles.is_empty() && cx.all_static(ctx, o))))
    }
}

/// 纯张量语义，分块都是常量且形状全静态
impl Speculate<'_> for linalg::UnPackOp {
    fn speculatability(&self, cx: &SpecCx<'_, '_>, o: OpId) -> Speculatability {
        let ctx = cx.ssa().ctx();
        Speculatability::when(cx.tensor_semantics(ctx, o) && self.inner_tiles.is_empty() && cx.all_static(ctx, o))
    }
}

/// first_active_lane 依赖活跃 lane，跨控制流挪动会变；specific_lane 可推测
impl Speculate<'_> for gpu::SubgroupBroadcastOp {
    fn speculatability(&self, _: &SpecCx<'_, '_>, _: OpId) -> Speculatability {
        Speculatability::when(self.broadcast_type == mlirformat::dialects::gpu::BroadcastType::specific_lane)
    }
}
