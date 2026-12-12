//! 每个 op 的块形状与要不要展开（MLIR `XeGPUBlockingPass::getTileShape` / `needsUnroll`）。

use alloc::vec::Vec;

use mlircontext::{OpId, Traits, Type, ValueId};
use mlirformat::SsaCfg;
use mlirformat::dialects::xegpu;

use super::super::common::fixed_dims;
use super::super::layout::{Layout, TensorDesc};
use super::recover::Layouts;
use crate::PassCx;

/// 值（向量或描述符）的形状
pub(super) fn shape_of(ty: &Type<'_>) -> Option<Vec<i64>> {
    fixed_dims(ty).or_else(|| Some(TensorDesc::parse(ty)?.shape))
}

/// 布局给出的块形状：子组级布局的 `inst_data`，没有就是整个形状
fn tile_of(layout: Option<&Layout>, ty: &Type<'_>) -> Option<Vec<i64>> {
    let l = layout.filter(|l| l.for_subgroup())?;
    let inst = l.inst_data();
    if inst.is_empty() { shape_of(ty) } else { Some(inst) }
}

fn ty(ssa: &SsaCfg<'_>, v: ValueId) -> Type<'static> {
    ssa.value(v).ty().owned()
}

/// 第 `idx` 个操作数的块形状
pub(super) fn operand_tile(ssa: &SsaCfg<'_>, ls: &mut Layouts, op: OpId, idx: usize) -> Option<Vec<i64>> {
    let v = ssa.op(op).operand(idx);
    let l = ls.operand(ssa, op, idx);
    tile_of(l.as_ref(), &ty(ssa, v))
}

/// 结果的块形状
pub(super) fn result_tile(ssa: &SsaCfg<'_>, ls: &mut Layouts, v: ValueId) -> Option<Vec<i64>> {
    let l = ls.value(ssa, v);
    tile_of(l.as_ref(), &ty(ssa, v))
}

/// 逐元素 op（MLIR `hasElementwiseMappableTraits`）
pub(super) fn elementwise(cx: PassCx<'_>, ssa: &SsaCfg<'_>, op: OpId) -> bool {
    let d = ssa.op(op).data();
    cx.ctx().has_trait(d, Traits::ELEMENTWISE) && cx.ctx().has_trait(d, Traits::VECTORIZABLE) && ssa.op(op).results().len() == 1
}

/// op 的目标块形状（`dpas` 为 `[批.., M, K, N]`）
pub(super) fn op_tile(cx: PassCx<'_>, ssa: &SsaCfg<'_>, ls: &mut Layouts, op: OpId) -> Option<Vec<i64>> {
    let r = ssa.op(op);
    if r.is::<xegpu::CreateNdDescOp>() {
        return result_tile(ssa, ls, r.result(0));
    }
    if r.is::<xegpu::LoadNdOp>() || r.is::<xegpu::PrefetchNdOp>() {
        return operand_tile(ssa, ls, op, 0);
    }
    if r.is::<xegpu::StoreNdOp>() {
        return operand_tile(ssa, ls, op, 1);
    }
    if let Some(c) = r.get::<xegpu::ConvertLayoutOp>() {
        let i = Layout::of_attr(&c.input_layout).map(|l| l.inst_data()).unwrap_or_default();
        let t = Layout::of_attr(&c.target_layout).map(|l| l.inst_data()).unwrap_or_default();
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
    if elementwise(cx, ssa, op) {
        return result_tile(ssa, ls, r.result(0));
    }
    None
}

/// 是否要展开：有工作组级布局的不展开；有操作数或结果的块形状与本身形状不同（描述符则是布局带 `inst_data`）才展开
pub(super) fn needs_unroll(ssa: &SsaCfg<'_>, ls: &mut Layouts, op: OpId) -> bool {
    let r = ssa.op(op);
    let n = r.operands().len();
    let results: Vec<ValueId> = r.results().to_vec();
    let wg = |l: Option<Layout>| l.is_some_and(|l| !l.for_subgroup());
    if (0..n).any(|i| wg(ls.operand(ssa, op, i))) || results.iter().any(|&v| wg(ls.value(ssa, v))) {
        return false;
    }
    let unrollable = |v: ValueId, tile: &[i64]| {
        let t = ty(ssa, v);
        if let Some(td) = TensorDesc::parse(&t) {
            return td.layout.is_some_and(|l| !l.inst_data().is_empty());
        }
        fixed_dims(&t).is_some_and(|d| d != tile)
    };
    let operands = (0..n).any(|i| operand_tile(ssa, ls, op, i).is_some_and(|t| unrollable(r.operand(i), &t)));
    let res = results.iter().any(|&v| result_tile(ssa, ls, v).is_some_and(|t| unrollable(v, &t)));
    let convert = r.get::<xegpu::ConvertLayoutOp>().is_some_and(|c| Layout::of_attr(&c.target_layout).is_some_and(|l| !l.inst_data().is_empty()));
    operands || res || convert
}
