//! 每个 op 的块形状与要不要展开（MLIR `XeGPUBlockingPass::getTileShape` / `needsUnroll`）。

use crate::analysis::{LayoutOps, XeGpuLayouts, fixed_vector_dims};
use alloc::vec::Vec;

use mlircontext::{OpId, Traits, Ty, TypeData, ValueId, TypeTrait, Context};
use mlircontext::StaticSingleAssignment;
use mlirformat::dialects::{vector, xegpu};

use mlirformat::dialects::xegpu::{DistributeLayout as Layout, TensorDesc};
use crate::PassCx;

/// 值（向量或描述符）的形状
pub(super) fn shape_of(ctx: &Context, ty: Ty) -> Option<Vec<i64>> {
    fixed_vector_dims(ctx, ty).or_else(|| Some(TensorDesc::of(ty, ctx)?.shape))
}

/// 布局给出的块形状：子组级布局的 `inst_data`，没有就是整个形状
fn tile_of(ctx: &Context, layout: Option<&Layout>, ty: Ty) -> Option<Vec<i64>> {
    let l = layout.filter(|l| l.for_subgroup())?;
    let inst = l.inst_data();
    if inst.is_empty() { shape_of(ctx, ty) } else { Some(inst) }
}

fn ty(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Ty {
    ssa.value(v).ty()
}

/// 第 `idx` 个操作数的块形状
pub(super) fn operand_tile(ssa: &StaticSingleAssignment<'_>, ls: &mut XeGpuLayouts, op: OpId, idx: usize) -> Option<Vec<i64>> {
    let ctx = ssa.ctx();
    let v = ssa.op(op).operands()[idx];
    let l = ls.operand(ssa, op, idx);
    tile_of(ctx, l.as_ref(), ty(ssa, v))
}

/// 结果的块形状
pub(super) fn result_tile(ssa: &StaticSingleAssignment<'_>, ls: &mut XeGpuLayouts, v: ValueId) -> Option<Vec<i64>> {
    let ctx = ssa.ctx();
    let l = ls.value(ssa, v);
    tile_of(ctx, l.as_ref(), ty(ssa, v))
}

/// 逐元素 op（MLIR `hasElementwiseMappableTraits`）
pub(super) fn elementwise(cx: PassCx<'_>, ssa: &StaticSingleAssignment<'_>, op: OpId) -> bool {
    let d = ssa.op(op).data();
    cx.ctx().has_trait(d, Traits::ELEMENTWISE) && cx.ctx().has_trait(d, Traits::VECTORIZABLE) && ssa.op(op).results().len() == 1
}

/// op 的目标块形状（`dpas` 为 `[批.., M, K, N]`）
pub(super) fn op_tile(cx: PassCx<'_>, ssa: &StaticSingleAssignment<'_>, ls: &mut XeGpuLayouts, op: OpId) -> Option<Vec<i64>> {
    let ctx = cx.ctx();
    let r = ssa.op(op);
    if r.is::<xegpu::CreateNdDescOp>() {
        return result_tile(ssa, ls, r.results()[0]);
    }
    if r.is::<xegpu::LoadNdOp>() || r.is::<xegpu::PrefetchNdOp>() {
        return operand_tile(ssa, ls, op, 0);
    }
    if r.is::<xegpu::StoreNdOp>() {
        return operand_tile(ssa, ls, op, 1);
    }
    if r.is::<xegpu::LoadGatherOp>() || r.is::<xegpu::LoadMatrixOp>() {
        return result_tile(ssa, ls, r.results()[0]);
    }
    if r.is::<xegpu::StoreScatterOp>() || r.is::<xegpu::StoreMatrixOp>() {
        return operand_tile(ssa, ls, op, 0);
    }
    if let Some(c) = r.get::<xegpu::ConvertLayoutOp>() {
        let i = Layout::of(c.input_layout, ctx).map(|l| l.inst_data()).unwrap_or_default();
        let t = Layout::of(c.target_layout, ctx).map(|l| l.inst_data()).unwrap_or_default();
        return Some(if i.iter().product::<i64>() >= t.iter().product::<i64>() { i } else { t });
    }
    if let Some(d) = r.get::<xegpu::DpasOp>() {
        let a = operand_tile(ssa, ls, op, 0).filter(|t| t.len() >= 2)?;
        let b = operand_tile(ssa, ls, op, 1).filter(|t| t.len() >= 2)?;
        let batch = a.len() - 2;
        if b.len() - 2 != batch || a[..batch] != b[..batch] || a[batch + 1] != b[batch] {
            return None;
        }
        if d.acc.is_some() {
            let c = operand_tile(ssa, ls, op, 2)?;
            let mut want = a[..batch].to_vec();
            want.push(a[batch]);
            want.push(b[batch + 1]);
            if c != want {
                return None;
            }
        }
        let mut t = a[..batch].to_vec();
        t.extend([a[batch], a[batch + 1], b[batch + 1]]);
        return Some(t);
    }
    if let Some(d) = r.get::<xegpu::DpasMxOp>() {
        let a = operand_tile(ssa, ls, op, 0).filter(|t| t.len() >= 2)?;
        let b = operand_tile(ssa, ls, op, 1).filter(|t| t.len() >= 2)?;
        let batch = a.len() - 2;
        if b.len() - 2 != batch || a[..batch] != b[..batch] || a[batch + 1] != b[batch] {
            return None;
        }
        let mut idx = 2;
        if d.acc.is_some() {
            let c = operand_tile(ssa, ls, op, idx)?;
            let mut want = a[..batch].to_vec();
            want.extend([a[batch], b[batch + 1]]);
            if c != want {
                return None;
            }
            idx += 1;
        }
        let mut sa = None;
        if d.scale_a.is_some() {
            let t = operand_tile(ssa, ls, op, idx).filter(|t| t.len() >= 2)?;
            if t[t.len() - 2] != a[batch] {
                return None;
            }
            sa = t.last().copied();
            idx += 1;
        }
        let mut sb = None;
        if d.scale_b.is_some() {
            let t = operand_tile(ssa, ls, op, idx).filter(|t| t.len() >= 2)?;
            if t.last() != b.last() {
                return None;
            }
            sb = Some(t[t.len() - 2]);
        }
        let s = match (sa, sb) {
            (Some(x), Some(y)) if x != y => return None,
            (Some(x), _) | (None, Some(x)) => x,
            (None, None) => 1,
        };
        let mut t = a[..batch].to_vec();
        t.extend([a[batch], a[batch + 1], b[batch + 1], s]);
        return Some(t);
    }
    if elementwise(cx, ssa, op) {
        return result_tile(ssa, ls, r.results()[0]);
    }
    if r.is::<vector::MultiDimReductionOp>() {
        return operand_tile(ssa, ls, op, 0);
    }
    if r.is::<vector::TransposeOp>() || r.is::<vector::BroadcastOp>() || r.is::<vector::StepOp>() || r.is::<vector::CreateMaskOp>() || r.is::<vector::ConstantMaskOp>() {
        return result_tile(ssa, ls, r.results()[0]);
    }
    None
}

/// 是否要展开：有工作组级布局的不展开；有操作数或结果的块形状与本身形状不同（描述符则是布局带 `inst_data`）才展开
pub(super) fn needs_unroll(ssa: &StaticSingleAssignment<'_>, ls: &mut XeGpuLayouts, op: OpId) -> bool {
    let ctx = ssa.ctx();
    let r = ssa.op(op);
    let n = r.operands().len();
    let results: Vec<ValueId> = r.results().to_vec();
    let wg = |l: Option<Layout>| l.is_some_and(|l| !l.for_subgroup());
    if (0..n).any(|i| wg(ls.operand(ssa, op, i))) || results.iter().any(|&v| wg(ls.value(ssa, v))) {
        return false;
    }
    let unrollable = |v: ValueId, tile: &[i64]| {
        let t = ty(ssa, v);
        if let Some(td) = TensorDesc::of(t, ctx) {
            return td.layout.is_some_and(|l| !l.inst_data().is_empty());
        }
        fixed_vector_dims(ctx, t).is_some_and(|d| d != tile)
    };
    let operands = (0..n).any(|i| operand_tile(ssa, ls, op, i).is_some_and(|t| unrollable(r.operands()[i], &t)));
    let res = results.iter().any(|&v| result_tile(ssa, ls, v).is_some_and(|t| unrollable(v, &t)));
    // 带 `inst_data` 的 `convert_layout` 要去掉它；标量的直接用源（上游的展开规则也会处理）
    let convert = r.get::<xegpu::ConvertLayoutOp>().is_some_and(|c| fixed_vector_dims(ctx, c.result).is_none() || Layout::of(c.target_layout, ctx).is_some_and(|l| !l.inst_data().is_empty()));
    operands || res || convert
}
