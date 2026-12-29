//! 要转换的 op（MLIR `getOpToConvert`）：从每个 contract / 能映射成矩阵逐元素的 op 出发，反复取后向切片（只经
//! 有向量结果的 op）与前向切片（只经有向量操作数的 op），整片都能转才收下；最后按程序顺序排。

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec::Vec;

use mlircontext::{OpId, Traits, ValueId};
use mlirformat::{AffineExpr, Shaped};
use mlirformat::dialects::{arith, scf, vector};
use mlircontext::{Def, StaticSingleAssignment};

use super::{K, M, N, fixed_dims, is_gemm, maps, minor_identity, mma_sync, mnk, perm_map, strides, wmma};
use crate::PassCx;

/// 有序集合（插入顺序）
#[derive(Default)]
struct SetVec {
    items: Vec<OpId>,
    seen: BTreeSet<OpId>,
}

impl SetVec {
    fn insert(&mut self, o: OpId) {
        if self.seen.insert(o) {
            self.items.push(o);
        }
    }

    fn contains(&self, o: OpId) -> bool {
        self.seen.contains(&o)
    }
}

fn has_vector_result(ssa: &StaticSingleAssignment<'_>, o: OpId) -> bool {
    let ctx = ssa.ctx();
    ssa.op(o).results().iter().any(|&r| super::is_vec(ctx, ssa.value(r).ty()))
}

fn has_vector_operand(ssa: &StaticSingleAssignment<'_>, o: OpId) -> bool {
    let ctx = ssa.ctx();
    ssa.op(o).operands().iter().any(|&v| super::is_vec(ctx, ssa.value(v).ty()))
}

/// 后向切片（MLIR `getBackwardSlice`，不含自身；块参数经父 op）
fn backward(cx: PassCx<'_>, ssa: &StaticSingleAssignment<'_>, op: OpId, out: &mut SetVec) {
    let mut visited = BTreeSet::new();
    visited.insert(op);
    let mut local = SetVec::default();
    backward_impl(cx, ssa, op, &mut visited, &mut local, true);
    for o in local.items {
        if o != op {
            out.insert(o);
        }
    }
}

fn backward_impl(cx: PassCx<'_>, ssa: &StaticSingleAssignment<'_>, op: OpId, visited: &mut BTreeSet<OpId>, out: &mut SetVec, root: bool) {
    if !root && !has_vector_result(ssa, op) {
        return;
    }
    let operands: Vec<ValueId> = ssa.op(op).operands().to_vec();
    for v in operands {
        match ssa.value(v).def() {
            Def::Result(d, _) => {
                if !out.contains(d) && visited.insert(d) {
                    backward_impl(cx, ssa, d, visited, out, false);
                    visited.remove(&d);
                }
            }
            Def::Arg(b, _) => {
                let Some(p) = ssa.block(b).parent_op() else { continue };
                let r = ssa.op(p);
                let single = r.regions().len() == 1 && ssa.region(r.regions()[0]).blocks().len() == 1;
                if !out.contains(p) && single && !cx.ctx().has_trait(r.data(), Traits::IS_ISOLATED_FROM_ABOVE) {
                    backward_impl(cx, ssa, p, visited, out, false);
                }
            }
            Def::Forward(_) => {}
        }
    }
    out.insert(op);
}

/// 前向切片（MLIR `getForwardSliceImpl`）：嵌套 op 与结果的使用者
fn forward_impl(ssa: &StaticSingleAssignment<'_>, op: OpId, visited: &mut BTreeSet<OpId>, out: &mut SetVec) {
    if !has_vector_operand(ssa, op) {
        return;
    }
    let nested: Vec<OpId> = ssa.op(op).regions().iter().flat_map(|&r| ssa.region(r).blocks().to_vec()).flat_map(|b| ssa.block(b).ops().collect::<Vec<_>>()).collect();
    for n in nested {
        if !out.contains(n) {
            visited.insert(n);
            forward_impl(ssa, n, visited, out);
            visited.remove(&n);
        }
    }
    users_forward(ssa, &ssa.op(op).results().to_vec(), visited, out);
    out.insert(op);
}

fn users_forward(ssa: &StaticSingleAssignment<'_>, vals: &[ValueId], visited: &mut BTreeSet<OpId>, out: &mut SetVec) {
    for &v in vals {
        let users: Vec<OpId> = ssa.value(v).uses().iter().map(|u| u.op).collect();
        for u in users {
            if !out.contains(u) && visited.insert(u) {
                forward_impl(ssa, u, visited, out);
                visited.remove(&u);
            }
        }
    }
}

/// 一个 op 的前向切片（不含自身）
fn forward(ssa: &StaticSingleAssignment<'_>, op: OpId, out: &mut SetVec) {
    let mut local = SetVec::default();
    let mut visited = BTreeSet::new();
    if let Some(f) = ssa.op(op).get::<scf::For>() {
        // 循环：从结果与迭代参数出发
        let mut vals = ssa.op(op).results().to_vec();
        if let Some(&b) = ssa.region(f.region).blocks().first() {
            vals.extend_from_slice(&ssa.block(b).args()[1..]);
        }
        for v in vals {
            users_forward(ssa, &[v], &mut visited, &mut local);
        }
    } else {
        visited.insert(op);
        forward_impl(ssa, op, &mut visited, &mut local);
    }
    for o in local.items {
        if o != op {
            out.insert(o);
        }
    }
}

/// 从 `op` 出发的整片（MLIR `getSliceContract`）
fn slice_of(cx: PassCx<'_>, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Vec<OpId> {
    let mut s = SetVec::default();
    s.insert(op);
    let mut i = 0;
    while i < s.items.len() {
        let cur = s.items[i];
        backward(cx, ssa, cur, &mut s);
        forward(ssa, cur, &mut s);
        i += 1;
    }
    s.items
}

/// 静态已知的行步长（MLIR `getStaticallyKnownRowStride`）
pub(super) fn row_stride(ssa: &StaticSingleAssignment<'_>, base: ValueId, perm: &mlirformat::AffineMap) -> Option<i64> {
    let ctx = ssa.ctx();
    let ty = ssa.value(base).ty();
    let rank = Shaped::dims_of(ty, ctx)?.len();
    let st = strides(ctx, ty)?;
    if rank < 2 {
        return Some(0);
    }
    if st.last() != Some(&1) || perm.results.len() != 2 {
        return None;
    }
    let mut idx = st.len();
    for e in &perm.results {
        match e {
            AffineExpr::Const(c) => return (*c == 0).then_some(0),
            AffineExpr::Dim(d) => idx = idx.min(*d as usize),
            _ => return None,
        }
    }
    if idx + 1 >= st.len() {
        return None;
    }
    let s = st[idx];
    (s != Shaped::DYNAMIC).then_some(s)
}

fn read_ok_wmma(ssa: &StaticSingleAssignment<'_>, o: OpId) -> bool {
    let ctx = ssa.ctx();
    let Some(r) = ssa.op(o).get::<vector::TransferReadOp>() else { return false };
    let Some(map) = perm_map(ctx, r.permutation_map) else { return false };
    if !r.mask.is_empty() || map.has_out_of_bounds_dim(ctx, &r.in_bounds) || fixed_dims(ctx, r.vector).is_none_or(|d| d.len() != 2) {
        return false;
    }
    if row_stride(ssa, r.base, &map).is_none() {
        return false;
    }
    if Shaped::int_width_of(ctx.elem(r.vector), ctx).is_some_and(|(w, _)| w == 8) {
        let res = ssa.op(o).results()[0];
        let users: Vec<OpId> = ssa.value(res).uses().iter().map(|u| u.op).collect();
        if users.len() != 1 || !(ssa.op(users[0]).is::<arith::ExtSI>() || ssa.op(users[0]).is::<arith::ExtUI>()) {
            return false;
        }
    }
    map.results.contains(&AffineExpr::Dim(map.dims.saturating_sub(1)))
}

fn write_ok_wmma(ssa: &StaticSingleAssignment<'_>, o: OpId) -> bool {
    let ctx = ssa.ctx();
    let Some(w) = ssa.op(o).get::<vector::TransferWriteOp>() else { return false };
    let Some(map) = perm_map(ctx, w.permutation_map) else { return false };
    if map.results.is_empty() || !w.mask.is_empty() || map.has_out_of_bounds_dim(ctx, &w.in_bounds) {
        return false;
    }
    if fixed_dims(ctx, ssa.value(w.value_to_store).ty()).is_none_or(|d| d.len() != 2) {
        return false;
    }
    if row_stride(ssa, w.base, &map).is_none_or(|s| s == 0) {
        return false;
    }
    map.results.get(1) == Some(&AffineExpr::Dim(map.dims.saturating_sub(1)))
}

/// 能在 nvgpu 路径上换成 warp 矩阵读写（MLIR `canLowerToWarpMatrixOperation`）
fn xfer_ok_nvgpu(ssa: &StaticSingleAssignment<'_>, o: OpId) -> bool {
    let ctx = ssa.ctx();
    let r = ssa.op(o);
    let (base, vec_ty, map, mask, in_bounds, write) = if let Some(x) = r.get::<vector::TransferReadOp>() {
        (x.base, x.vector.clone(), x.permutation_map.clone(), x.mask.clone(), x.in_bounds.clone(), false)
    } else if let Some(x) = r.get::<vector::TransferWriteOp>() {
        (x.base, ssa.value(x.value_to_store).ty(), x.permutation_map.clone(), x.mask.clone(), x.in_bounds.clone(), true)
    } else {
        return false;
    };
    let Some(map) = perm_map(ctx, map) else { return false };
    if !mask.is_empty() || map.has_out_of_bounds_dim(ctx, &in_bounds) || (write && map.results.is_empty()) {
        return false;
    }
    if fixed_dims(ctx, vec_ty).is_none_or(|d| d.len() != 2) || (write && !minor_identity(&map)) {
        return false;
    }
    strides(ctx, ssa.value(base).ty()).is_some_and(|s| s.last() == Some(&1))
}

/// 第一个 contract 使用者
pub(super) fn user_contract(ssa: &StaticSingleAssignment<'_>, o: OpId) -> Option<OpId> {
    let res = *ssa.op(o).results().first()?;
    ssa.value(res).uses().iter().map(|u| u.op).find(|&u| ssa.op(u).is::<vector::ContractionOp>())
}

fn supported(_cx: PassCx<'_>, ssa: &StaticSingleAssignment<'_>, o: OpId, nv: bool) -> bool {
    let ctx = _cx.ctx();
    let r = ssa.op(o);
    if r.is::<scf::For>() || r.is::<scf::YieldOp>() {
        return true;
    }
    if r.is::<vector::TransferReadOp>() {
        return if nv { xfer_ok_nvgpu(ssa, o) } else { read_ok_wmma(ssa, o) };
    }
    if r.is::<vector::TransferWriteOp>() {
        return if nv { xfer_ok_nvgpu(ssa, o) } else { write_ok_wmma(ssa, o) };
    }
    if r.is::<vector::ExtractStridedSliceOp>() {
        return nv && mma_sync::extract_ok(ssa, o);
    }
    if let Some(c) = r.get::<vector::ContractionOp>() {
        let want = if nv { mnk(&[[M, K], [N, K], [M, N]]) } else { mnk(&[[M, K], [K, N], [M, N]]) };
        return is_gemm(ctx, &c) && maps(ctx, &c).is_some_and(|m| m == want);
    }
    if let Some(k) = r.get::<arith::Constant>() {
        return fixed_dims(ctx, k.result).is_some_and(|d| d.len() == 2) && mlirformat::Const::of(ctx, k.value).is_some_and(|c| c.elements && c.is_splat());
    }
    if let Some(b) = r.get::<vector::BroadcastOp>() {
        return fixed_dims(ctx, b.vector).is_some_and(|d| d.len() == 2);
    }
    let int_ext = |input: ValueId, res: ValueId| {
        ssa.value(input).defining::<vector::TransferReadOp>().is_some() && ssa.value(res).uses().iter().all(|u| ssa.op(u.op).is::<vector::ContractionOp>())
    };
    if let Some(e) = r.get::<arith::ExtSI>() {
        return int_ext(e.input, r.results()[0]);
    }
    if let Some(e) = r.get::<arith::ExtUI>() {
        return int_ext(e.input, r.results()[0]);
    }
    if r.is::<arith::ExtF>() || r.is::<arith::TruncF>() {
        return true;
    }
    wmma::elementwise_kind(r.name()).is_some()
}

/// 要转换的 op，按程序顺序
pub(super) fn ops_to_convert(cx: PassCx<'_>, ssa: &StaticSingleAssignment<'_>, root: OpId, nv: bool) -> Vec<OpId> {
    let order: Vec<OpId> = ssa.op(root).preorder().collect();
    let pos: BTreeMap<OpId, usize> = order.iter().enumerate().map(|(i, &o)| (o, i)).collect();
    let mut set = BTreeSet::new();
    for &o in &order {
        let r = ssa.op(o);
        if !r.is::<vector::ContractionOp>() && wmma::elementwise_kind(r.name()).is_none() {
            continue;
        }
        if set.contains(&o) {
            continue;
        }
        let s = slice_of(cx, ssa, o);
        if s.iter().any(|&x| !supported(cx, ssa, x, nv)) {
            continue;
        }
        set.extend(s);
    }
    let mut out: Vec<OpId> = set.into_iter().collect();
    out.sort_by_key(|o| pos.get(o).copied().unwrap_or(usize::MAX));
    out
}
