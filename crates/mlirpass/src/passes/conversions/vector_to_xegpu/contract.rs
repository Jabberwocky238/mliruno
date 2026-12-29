//! `vector.contract` → `xegpu.dpas`（MLIR `ContractionLowering`），以及先跑的 `populatePrepareVectorToMMAPatterns`：
//! 把矩阵乘规整成行主序（`PrepareContractToGPUMMA`），转置并进前面的 `transfer_read`（`CombineTransferReadOpTranspose`）。

use crate::consts::CtxBuild;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, OpId, Ty, TypeData, ValueId, AttrTrait, Context};
use mlirformat::{AffineExpr, AffineMap, Shaped, Const};
use mlirformat::dialects::{arith, vector, xegpu};

use crate::{Rewriter, Rule};

const M: AffineExpr = AffineExpr::Dim(0);
const N: AffineExpr = AffineExpr::Dim(1);
const K: AffineExpr = AffineExpr::Dim(2);

fn map2(a: AffineExpr, b: AffineExpr) -> AffineMap {
    AffineMap { dims: 3, syms: 0, results: vec![a, b] }
}

/// `(m, k)`、`(k, n)`、`(m, n)`
fn row_major() -> Vec<AffineMap> {
    vec![map2(M, K), map2(K, N), map2(M, N)]
}

fn maps_of(ctx: &Context, a: Attr) -> Option<Vec<AffineMap>> {
    let AttrData::Array(xs) = ctx.attr_data(a) else { return None };
    xs.iter().map(|x| AffineMap::of(*x, ctx)).collect()
}

/// 迭代类型名（`#vector.iterator_type<parallel>` 的 `parallel`）
fn iterator_names(ctx: &Context, a: Attr) -> Option<Vec<alloc::string::String>> {
    let AttrData::Array(xs) = ctx.attr_data(a) else { return None };
    xs.iter()
        .map(|x| match ctx.attr_data(*x) {
            AttrData::Extended { ext, .. } => ext.body.as_deref().and_then(|b| b.trim().strip_prefix('<')?.strip_suffix('>')).map(alloc::string::String::from),
            AttrData::Str { text: lit, .. } => Some(alloc::string::String::from(ctx.sym_str(*lit))),
            _ => None,
        })
        .collect()
}

fn kind_is_add(ctx: &Context, k: &Option<Attr>) -> bool {
    match k.map(|x| ctx.attr_data(x)) {
        None => true,
        Some(AttrData::Extended { ext, .. }) => ext.body.as_deref().map(str::trim) == Some("<add>"),
        _ => false,
    }
}

fn transpose(rw: &mut Rewriter<'_, '_>, v: ValueId, before: OpId) -> Option<ValueId> {
    let ctx = rw.ctx();
    let t = rw.ty_of(v);
    let mut shape = Shaped::dims_of(t, ctx)?;
    shape.reverse();
    let result = ctx.vector(&shape, ctx.elem(t).clone());
    Some(rw.create_value(&vector::TransposeOp { vector: v, permutation: ctx.dense_i64(&[1, 0]), result: result, ..Default::default() }, before))
}

pub(super) struct ContractionLowering;

impl<'a> Rule<'a> for ContractionLowering {
    type Root = vector::ContractionOp;

    fn rewrite(&self, c: &vector::ContractionOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if !kind_is_add(&c.kind) {
            return false;
        }
        let rank = |v: ValueId| Shaped::dims_of(rw.ty_of(v), ctx).map(|d| d.len());
        if rank(c.acc) != Some(2) || rank(c.lhs) != Some(2) || rank(c.rhs) != Some(2) {
            return false;
        }
        if maps_of(ctx, c.indexing_maps) != Some(row_major()) {
            return false;
        }
        rw.replace_with(op, &xegpu::DpasOp { lhs: c.lhs, rhs: c.rhs, acc: Some(c.acc), result: c.result, ..Default::default() })
    }
}

pub(super) struct PrepareContract;

impl<'a> Rule<'a> for PrepareContract {
    type Root = vector::ContractionOp;

    fn rewrite(&self, c: &vector::ContractionOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(iters) = iterator_names(ctx, c.iterator_types) else { return false };
        if iters.len() < 3 || iters[0] != "parallel" || iters[1] != "parallel" || iters[2] != "reduction" {
            return false;
        }
        let Some(maps) = maps_of(ctx, c.indexing_maps) else { return false };
        let is = |a: (AffineExpr, AffineExpr), b: (AffineExpr, AffineExpr), r: (AffineExpr, AffineExpr)| maps == vec![map2(a.0, a.1), map2(b.0, b.1), map2(r.0, r.1)];
        let (mut lhs, mut rhs) = (c.lhs, c.rhs);
        // (交换, 转 lhs, 转 rhs)：交换在转置之前
        let (swap, tl, tr) = if is((M, K), (K, N), (M, N)) {
            return false;
        } else if is((M, K), (N, K), (M, N)) {
            (false, false, true)
        } else if is((K, M), (K, N), (M, N)) {
            (false, true, false)
        } else if is((K, M), (N, K), (M, N)) {
            (false, true, true)
        } else if is((M, K), (K, N), (N, M)) {
            (true, true, true)
        } else if is((M, K), (N, K), (N, M)) {
            (true, false, true)
        } else if is((K, M), (K, N), (N, M)) {
            (true, true, false)
        } else if is((K, M), (N, K), (N, M)) {
            (true, false, false)
        } else {
            return false;
        };
        if swap {
            core::mem::swap(&mut lhs, &mut rhs);
        }
        // 同上游的建立顺序：先 rhs 后 lhs
        if tr {
            let Some(t) = transpose(rw, rhs, op) else { return false };
            rhs = t;
        }
        if tl {
            let Some(t) = transpose(rw, lhs, op) else { return false };
            lhs = t;
        }
        let indexing_maps = AttrData::Array(row_major().iter().map(|m| m.attr(ctx)).collect());
        rw.replace_with(op, &vector::ContractionOp { lhs, rhs, indexing_maps: ctx.attr(indexing_maps), ..c.clone() })
    }
}

/// 扩展 op：(源, 种类 0=si 1=ui 2=f)
fn ext_source(rw: &Rewriter<'_, '_>, v: ValueId) -> Option<(ValueId, u8)> {
    let d = rw.ssa().value(v).defining_op()?;
    let o = rw.ssa().op(d);
    if let Some(e) = o.get::<arith::ExtSI>() {
        return Some((e.input, 0));
    }
    if let Some(e) = o.get::<arith::ExtUI>() {
        return Some((e.input, 1));
    }
    o.get::<arith::ExtF>().map(|e| (e.input, 2))
}

pub(super) struct CombineTransferReadTranspose;

impl<'a> Rule<'a> for CombineTransferReadTranspose {
    type Root = vector::TransposeOp;

    fn rewrite(&self, t: &vector::TransposeOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let (mut source, ext) = match ext_source(rw, t.vector) {
            Some((s, k)) => (s, Some(k)),
            None => (t.vector, None),
        };
        let mut result_ty = t.result.clone();
        if ext.is_some() {
            let Some(shape) = Shaped::dims_of(t.result, ctx) else { return false };
            result_ty = ctx.vector(&shape, ctx.elem(rw.ty_of(source)).clone());
        }
        let Some(r) = rw.ssa().value(source).defining::<vector::TransferReadOp>() else { return false };
        let Some(read_map) = AffineMap::of(r.permutation_map, ctx) else { return false };
        if read_map.results.is_empty() || !r.mask.is_empty() || read_map.has_out_of_bounds_dim(&r.in_bounds) {
            return false;
        }
        let Some(perm) = Const::ints_of(ctx, t.permutation).and_then(|vs| vs.iter().map(|&i| u32::try_from(i).ok()).collect::<Option<Vec<u32>>>()) else { return false };
        let pmap = AffineMap { dims: perm.len() as u32, syms: 0, results: perm.iter().map(|&p| AffineExpr::Dim(p)).collect() };
        let new_map = pmap.compose(&read_map);
        source = rw.create_value(&vector::TransferReadOp { permutation_map: new_map.attr(ctx), vector: result_ty, ..r.clone() }, op);
        let v = match ext {
            Some(0) => rw.create_value(&arith::ExtSI { input: source, out: t.result, ..Default::default() }, op),
            Some(1) => rw.create_value(&arith::ExtUI { input: source, out: t.result, ..Default::default() }, op),
            Some(_) => rw.create_value(&arith::ExtF { input: source, out: t.result, ..Default::default() }, op),
            None => source,
        };
        rw.replace(op, &[v]);
        true
    }
}
