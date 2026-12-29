//! `LowerVectorMultiReduction`：`vector.multi_reduction` 展开成 `vector.reduction` 或逐行的 arith（MLIR
//! `LowerVectorMultiReduction.cpp`）。同上游分三轮贪心改写：先转置把归约维挪到最内（或最外），再摊平成二维，最后按行展开。
//! 被 `vector.mask` 包着时遮罩跟着转置、摊平、取行。

use crate::consts::CtxBuild;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, Dim, OpId, Ty, TypeData, ValueId, Context};
use mlirformat::{Const, Scalar, Shaped};
use mlirformat::dialects::{arith, vector};
use mlircontext::{At, StaticSingleAssignment};

use super::Canonicalize;
use crate::behaviors::{vector_combine, vector_masking};
use crate::{Pass, PassCx, PassError, Rewriter, Rule, RuleTable};

/// 归约维放在哪一头（选项 `lowering-strategy`）
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MultiReductionLowering {
    /// 归约维在最外，逐行用 arith 合并（缺省）
    InnerParallel,
    /// 归约维在最内，逐行 `vector.reduction`
    InnerReduction,
}

/// `vector.multi_reduction` → `vector.reduction` / arith
pub struct LowerVectorMultiReduction {
    stages: [Canonicalize; 3],
}

impl LowerVectorMultiReduction {
    pub fn new(strategy: MultiReductionLowering) -> Self {
        let inner = strategy == MultiReductionLowering::InnerReduction;
        let stage = |f: &dyn Fn(&mut RuleTable)| {
            let mut d = Canonicalize::new();
            let mut t = RuleTable::new();
            f(&mut t);
            *d.rules_mut() = t;
            d
        };
        let reorder = stage(&|t| {
            t.add(InnerOuterDimReduction(inner));
        });
        let flatten = stage(&|t| {
            t.add(Flatten(inner));
        });
        let unroll = stage(&|t| {
            t.add(OneDimToReduction);
            if inner {
                t.add(TwoDimToReduction);
            } else {
                t.add(TwoDimToElementWise);
            }
        });
        Self { stages: [reorder, flatten, unroll] }
    }
}

impl Pass for LowerVectorMultiReduction {
    fn name(&self) -> &str {
        "lower-vector-multi-reduction"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        self.stages.iter().try_for_each(|s| s.run(cx, ssa, op, exec))
    }
}

// ---------------------------------------------------------------- 辅助

/// 向量的（各维长度，各维是否可伸缩）
fn shape(ctx: &Context, ty: Ty) -> Option<(Vec<i64>, Vec<bool>)> {
    let s = Shaped::of(Shaped::vector(ty, ctx)?, ctx);
    let dims = s.shape.as_ref()?;
    Some((dims.iter().map(i64::from).collect(), dims.iter().map(|d| matches!(d, Dim::Scalable(_))).collect()))
}

/// 改写的根（被遮罩时是外面的 `vector.mask`）与遮罩
fn root(rw: &Rewriter<'_, '_>, op: OpId) -> (OpId, Option<ValueId>) {
    vector_masking(rw, op).map_or((op, None), |(m, v)| (m, Some(v)))
}

/// 把刚建的 `inner` 包进 `vector.mask %mask { .. }`（MLIR `maskOperation`）；没有遮罩时原样
fn mask_op(rw: &mut Rewriter<'_, '_>, inner: OpId, mask: Option<ValueId>) -> ValueId {
    let v = rw.ssa().op(inner).results()[0];
    let Some(mask) = mask else { return v };
    let ty = rw.ty_of(v);
    let results_ty: Vec<Ty> = (&alloc::vec![ty]).iter().map(|t| t).copied().collect();
    let results_ty: Vec<Ty> = (&results_ty).iter().map(|t| *t).collect();
    let m = rw.create(&vector::MaskOp { mask, results: results_ty, ..Default::default() }, inner);
    let b = rw.add_block(rw.ssa().op(m).regions()[0]);
    let y = rw.create_at(&vector::YieldOp { operands: alloc::vec![v], ..Default::default() }, At::End(b));
    rw.move_before(inner, y);
    rw.ssa().op(m).results()[0]
}

fn transpose(rw: &mut Rewriter<'_, '_>, v: ValueId, perm: &[i64], before: OpId) -> ValueId {
    let ctx = rw.ctx();
    let (d, s) = shape(ctx, rw.ssa().value(v).ty()).unwrap_or_default();
    let d: Vec<i64> = perm.iter().map(|&p| d[p as usize]).collect();
    let s: Vec<bool> = perm.iter().map(|&p| s[p as usize]).collect();
    let result = ctx.scalable_vector(&d, &s, ctx.elem(rw.ty_of(v)).clone());
    rw.create_value(&vector::TransposeOp { vector: v, permutation: ctx.dense_i64(perm), result: result, ..Default::default() }, before)
}

fn shape_cast(rw: &mut Rewriter<'_, '_>, source: ValueId, result: Ty, before: OpId) -> ValueId {
    rw.create_value(&vector::ShapeCastOp { source, result: result, ..Default::default() }, before)
}

/// `v[i]`
fn extract(rw: &mut Rewriter<'_, '_>, v: ValueId, i: i64, before: OpId) -> ValueId {
    let ctx = rw.ctx();
    let ty = rw.ty_of(v);
    let (d, s) = shape(ctx, ty).unwrap_or_default();
    let result = if d.len() <= 1 { ctx.elem(ty).clone() } else { ctx.scalable_vector(&d[1..], &s[1..], ctx.elem(ty).clone()) };
    rw.create_value(&vector::ExtractOp { source: v, static_position: ctx.dense_i64(&[i]), result: result, ..Default::default() }, before)
}

/// 新的 `multi_reduction`（`red` 是各维是否归约），被遮罩时包进 `vector.mask`
fn multi_reduction(rw: &mut Rewriter<'_, '_>, r: &vector::MultiDimReductionOp, source: ValueId, acc: ValueId, red: &[bool], mask: Option<ValueId>, before: OpId) -> ValueId {
    let ctx = rw.ctx();
    let dims: Vec<i64> = red.iter().enumerate().filter(|&(_, &b)| b).map(|(i, _)| i as i64).collect();
    let dest = rw.ty_of(acc);
    let dest_ty = dest;
    let o = rw.create(&vector::MultiDimReductionOp { source, acc, kind: r.kind.clone(), reduction_dims: ctx.dense_i64(&dims), dest: dest_ty, ..Default::default() }, before);
    mask_op(rw, o, mask)
}

/// 源的秩与归约维
fn reduction(rw: &Rewriter<'_, '_>, r: &vector::MultiDimReductionOp) -> Option<(usize, Vec<i64>)> {
    let ctx = rw.ctx();
    let rank = shape(ctx, rw.ssa().value(r.source).ty())?.0.len();
    Some((rank, Const::ints_of(ctx, r.reduction_dims)?))
}

// ---------------------------------------------------------------- 规则

/// 转置，使归约维都在最内（`InnerReduction`）或最外。MLIR `InnerOuterDimReductionConversion`
struct InnerOuterDimReduction(bool);

impl<'a> Rule<'a> for InnerOuterDimReduction {
    type Root = vector::MultiDimReductionOp;

    fn rewrite(&self, r: &vector::MultiDimReductionOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((rank, red)) = reduction(rw, r) else { return false };
        let par: Vec<i64> = (0..rank as i64).filter(|d| !red.contains(d)).collect();
        if par.is_empty() {
            return false;
        }
        let n = red.len() as i64;
        let already = if self.0 { par.iter().copied().eq(0..par.len() as i64) } else { par.iter().copied().eq(n..n + par.len() as i64) };
        if already {
            return false;
        }
        let perm: Vec<i64> = if self.0 { par.iter().chain(&red).copied().collect() } else { red.iter().chain(&par).copied().collect() };
        let (root, mask) = root(rw, op);
        let mask = mask.map(|m| transpose(rw, m, &perm, root));
        let src = transpose(rw, r.source, &perm, root);
        let flags: Vec<bool> = (0..rank).map(|i| if self.0 { i >= rank - red.len() } else { i < red.len() }).collect();
        let v = multi_reduction(rw, r, src, r.acc, &flags, mask, root);
        rw.replace(root, &[v]);
        true
    }
}

/// 归约维与并行维各自连成一片后摊平成（至多）二维。MLIR `FlattenMultiReduction`
struct Flatten(bool);

impl<'a> Rule<'a> for Flatten {
    type Root = vector::MultiDimReductionOp;

    fn rewrite(&self, r: &vector::MultiDimReductionOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let src_ty = rw.ty_of(r.source);
        let Some((d, s)) = shape(ctx, src_ty) else { return false };
        let Some(red) = Const::ints_of(ctx, r.reduction_dims) else { return false };
        let rank = d.len();
        if rank < 2 || s.iter().filter(|&&x| x).count() > 1 {
            return false;
        }
        let is_red = |i: usize| red.contains(&(i as i64));
        if rank == 2 && is_red(0) != is_red(1) {
            return false;
        }
        let par: Vec<usize> = (0..rank).filter(|&i| !is_red(i)).collect();
        let start = if self.0 { 0 } else { red.len() };
        if par.iter().enumerate().any(|(k, &i)| i != start + k) {
            return false;
        }
        let par_shape: Vec<i64> = par.iter().map(|&i| d[i]).collect();
        let par_scal: Vec<bool> = par.iter().map(|&i| s[i]).collect();
        let red_scal = (0..rank).any(|i| is_red(i) && s[i]);
        let par_len: i64 = par_shape.iter().product();
        let red_len: i64 = (0..rank).filter(|&i| is_red(i)).map(|i| d[i]).product();
        let mut flags = Vec::new();
        let mut shape2 = Vec::new();
        let mut scal2 = Vec::new();
        if !par.is_empty() {
            flags.push(false);
            shape2.push(par_len);
            scal2.push(par_scal.contains(&true));
        }
        if !red.is_empty() {
            flags.push(true);
            shape2.push(red_len);
            scal2.push(red_scal);
        }
        if !self.0 && shape2.len() == 2 {
            flags.reverse();
            shape2.reverse();
            scal2.reverse();
        }
        let elem = ctx.elem(src_ty).clone();
        let (root, mask) = root(rw, op);
        let mask = mask.map(|m| {
            let mt = ctx.vector(&shape2, ctx.elem(rw.ty_of(m)).clone());
            shape_cast(rw, m, mt, root)
        });
        let cast = shape_cast(rw, r.source, ctx.scalable_vector(&shape2, &scal2, elem.clone()), root);
        let acc = if par.is_empty() { r.acc } else { shape_cast(rw, r.acc, ctx.scalable_vector(&[par_len], &[par_scal.contains(&true)], elem.clone()), root) };
        let v = multi_reduction(rw, r, cast, acc, &flags, mask, root);
        let v = if par.is_empty() { v } else { shape_cast(rw, v, ctx.scalable_vector(&par_shape, &par_scal, elem), root) };
        rw.replace(root, &[v]);
        true
    }
}

/// 二维、归约第 0 维 → 逐行用 arith 与 acc 合并。MLIR `TwoDimMultiReductionToElementWise`
struct TwoDimToElementWise;

impl<'a> Rule<'a> for TwoDimToElementWise {
    type Root = vector::MultiDimReductionOp;

    fn rewrite(&self, r: &vector::MultiDimReductionOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some((d, _)) = shape(ctx, rw.ssa().value(r.source).ty()) else { return false };
        if d.len() != 2 || Const::ints_of(ctx, r.reduction_dims).as_deref() != Some(&[0]) {
            return false;
        }
        let Some(kind) = r.kind.case_of("vector.kind").map(alloc::string::String::from) else { return false };
        let (root, mask) = root(rw, op);
        let mut result = r.acc;
        for i in 0..d[0] {
            let v = extract(rw, r.source, i, root);
            let m = mask.map(|m| extract(rw, m, i, root));
            let Some(x) = vector_combine(rw, &kind, v, result, None, m, root) else { return false };
            result = x;
        }
        rw.replace(root, &[result]);
        true
    }
}

/// 二维、归约第 1 维 → 逐行 `vector.reduction` 再插回结果向量。MLIR `TwoDimMultiReductionToReduction`
struct TwoDimToReduction;

impl<'a> Rule<'a> for TwoDimToReduction {
    type Root = vector::MultiDimReductionOp;

    fn rewrite(&self, r: &vector::MultiDimReductionOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some((d, _)) = shape(ctx, rw.ssa().value(r.source).ty()) else { return false };
        if d.len() != 2 || Const::ints_of(ctx, r.reduction_dims).as_deref() != Some(&[1]) {
            return false;
        }
        let dest = r.dest.clone();
        let Some(z) = Scalar::zero(ctx, ctx.elem(dest)) else { return false };
        let (root, mask) = root(rw, op);
        let value = Const::splat(z, dest.clone()).into_attr(ctx);
        let h_result = dest;
        let mut result = rw.create_value(&arith::Constant { value, result: h_result, ..Default::default() }, root);
        let elem = ctx.elem(dest).clone();
        for i in 0..d[0] {
            let v = extract(rw, r.source, i, root);
            let a = extract(rw, r.acc, i, root);
            let m = mask.map(|m| extract(rw, m, i, root));
            let dest_ty = elem;
            let o = rw.create(&vector::ReductionOp { vector: v, acc: alloc::vec![a], kind: r.kind.clone(), dest: dest_ty, ..Default::default() }, root);
            let x = mask_op(rw, o, m);
            result = rw.create_value(&vector::InsertOp { value_to_store: x, dest: result, static_position: ctx.dense_i64(&[i]), result: dest, ..Default::default() }, root);
        }
        rw.replace(root, &[result]);
        true
    }
}

/// 一维全归约 → `vector.reduction`。MLIR `OneDimMultiReductionToReduction`
struct OneDimToReduction;

impl<'a> Rule<'a> for OneDimToReduction {
    type Root = vector::MultiDimReductionOp;

    fn rewrite(&self, r: &vector::MultiDimReductionOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some((d, _)) = shape(ctx, rw.ssa().value(r.source).ty()) else { return false };
        if d.len() != 1 || Const::ints_of(ctx, r.reduction_dims).as_deref() != Some(&[0]) {
            return false;
        }
        let (root, mask) = root(rw, op);
        let dest_ty = r.dest;
        let o = rw.create(&vector::ReductionOp { vector: r.source, acc: alloc::vec![r.acc], kind: r.kind.clone(), dest: dest_ty, ..Default::default() }, root);
        let v = mask_op(rw, o, mask);
        rw.replace(root, &[v]);
        true
    }
}
