//! `tensor.pad` 的规范化规则（MLIR `TensorOps.cpp`）：零填充变 `cast`、吸收前后的 `tensor.cast`、常量填充量并进
//! 类型、正交的两层填充 / 连续同值填充合成一层

use alloc::vec::Vec;

use mlircontext::{AffineExpr, AffineMap, IntoStatic, OpId, Type, ValueId};
use mlirformat::Mapping;
use mlirformat::dialects::tensor;

use super::super::region_branch::Bound;
use super::bounds::{DYNAMIC, bound_int, mixed, preserves_static_information, split, tensor_shape};
use super::{Rewriter, Rule, RuleTable};
use crate::passes::{ComposedApply, Ofr};

pub(super) fn register(t: &mut RuleTable) {
    t.add(FoldStaticZeroPadding);
    t.add(FoldSourceTensorCast);
    t.add(FoldTargetTensorCast);
    t.add(FoldOrthogonalPaddings);
    t.add(FoldStaticPadding);
    t.add(FoldConsecutiveConstantPadding);
}

/// 一列填充量都确定是 0
fn all_zero(rw: &Rewriter<'_, '_>, bs: &[Bound]) -> bool {
    bs.iter().all(|&b| bound_int(rw, b) == Some(0))
}

/// 常量填充值（MLIR 的 `getConstantPaddingValue`）：`tensor.yield` 的值是常量，或定义在填充块外
pub(super) fn constant_padding_value(rw: &Rewriter<'_, '_>, p: &tensor::PadOp) -> Option<ValueId> {
    let &b = rw.ssa().region(p.region).blocks().first()?;
    let term = rw.ssa().block(b).ops().last()?;
    let v = rw.ssa().op(term).get::<tensor::YieldOp>()?.value;
    if rw.behaviors().fold().constant_attr(rw.ctx(), rw.ssa(), v).is_some() {
        return Some(v);
    }
    let inside = match rw.ssa().value(v).defining_op() {
        Some(d) => rw.ssa().op(d).parent_block() == Some(b),
        None => rw.ssa().block(b).args().contains(&v),
    };
    (!inside).then_some(v)
}

/// 新建 `tensor.pad`（region 由调用方填）
fn create_pad(rw: &mut Rewriter<'_, '_>, source: ValueId, low: &[Bound], high: &[Bound], nofold: bool, result: Type<'static>, before: OpId) -> OpId {
    let (low, static_low) = split(low);
    let (high, static_high) = split(high);
    rw.create(
        &tensor::PadOp {
            source,
            low,
            high,
            static_low,
            static_high,
            nofold,
            result: rw.ssa().interners().legacy_ty(&result),
            ..Default::default()
        },
        before,
    )
}

/// 高低填充都是 0：换成 `cast`（MLIR 的 `FoldStaticZeroPadding`）
struct FoldStaticZeroPadding;

impl<'a> Rule<'a> for FoldStaticZeroPadding {
    type Root = tensor::PadOp;

    fn rewrite(&self, r: &tensor::PadOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if !all_zero(rw, &mixed(&r.static_low, &r.low)) || !all_zero(rw, &mixed(&r.static_high, &r.high)) || r.nofold {
            return false;
        }
        let dest_ty = rw.ssa().interners().legacy_ty(rw.ssa().interners().legacy_type(r.result));
        let v = rw.create_value(&tensor::CastOp { source: r.source, dest: dest_ty, ..Default::default() }, op);
        rw.replace(op, &[v]);
        true
    }
}

/// 按源形状与静态填充量推出的结果形状（MLIR 的 `PadOp::inferResultType`）
fn infer_pad_shape(src: &[i64], low: &[i64], high: &[i64], result: &[i64]) -> Option<Vec<i64>> {
    if low.len() != src.len() || high.len() != src.len() || (!result.is_empty() && result.len() != src.len()) {
        return None;
    }
    Some(
        (0..src.len())
            .map(|i| {
                if src[i] == DYNAMIC || low[i] == DYNAMIC || high[i] == DYNAMIC {
                    result.get(i).copied().unwrap_or(DYNAMIC)
                } else {
                    src[i] + low[i] + high[i]
                }
            })
            .collect(),
    )
}

/// `pad(cast(x))`，cast 只丢静态信息：推出的结果类型不变就直接填 `x`，否则建新 pad 再 `cast` 回去（MLIR 的
/// `FoldSourceTensorCast`；与 MLIR 一样，新 pad 仍填原来的源）
struct FoldSourceTensorCast;

impl<'a> Rule<'a> for FoldSourceTensorCast {
    type Root = tensor::PadOp;

    fn rewrite(&self, r: &tensor::PadOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(c) = rw.ssa().value(r.source).defining::<tensor::CastOp>() else { return false };
        let src_ty = rw.ssa().value(c.source).ty().clone().into_static();
        if !preserves_static_information(rw.ssa().interners().legacy_type(c.dest), &src_ty) {
            return false;
        }
        let (Some(src), Some(res), Some(low), Some(high)) = (tensor_shape(&src_ty), tensor_shape(rw.ssa().interners().legacy_type(r.result)), r.static_low.ints(), r.static_high.ints()) else {
            return false;
        };
        let Some(shape) = infer_pad_shape(&src, &low, &high, &res) else { return false };
        let ty = Type::tensor(&shape, src_ty.element_type().clone());
        if ty == rw.ssa().interners().legacy_type(r.result).clone() {
            rw.set_operand(op, 0, c.source);
            return true;
        }
        let n = create_pad(rw, r.source, &mixed(&r.static_low, &r.low), &mixed(&r.static_high, &r.high), r.nofold, ty, op);
        let nr = rw.ssa().op(n).region(0);
        rw.clone_region(r.region, nr, &mut Mapping::default());
        let v = rw.ssa().op(n).result(0);
        let dest_ty = rw.ssa().interners().legacy_ty(rw.ssa().interners().legacy_type(r.result));
        let v = rw.create_value(&tensor::CastOp { source: v, dest: dest_ty, ..Default::default() }, op);
        rw.replace(op, &[v]);
        true
    }
}

/// pad 唯一的使用者是让类型更静态的 `cast`：pad 直接产生那个类型（MLIR 的 `FoldTargetTensorCast`）
struct FoldTargetTensorCast;

impl<'a> Rule<'a> for FoldTargetTensorCast {
    type Root = tensor::PadOp;

    fn rewrite(&self, r: &tensor::PadOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let result = rw.ssa().op(op).result(0);
        let &[u] = rw.ssa().value(result).uses() else { return false };
        let Some(c) = rw.ssa().op(u.op).get::<tensor::CastOp>() else { return false };
        if !preserves_static_information(rw.ssa().interners().legacy_type(r.result), rw.ssa().interners().legacy_type(c.dest)) {
            return false;
        }
        let cdest = rw.ssa().interners().legacy_type(c.dest).clone();
        let n = create_pad(rw, r.source, &mixed(&r.static_low, &r.low), &mixed(&r.static_high, &r.high), r.nofold, cdest, op);
        let nr = rw.ssa().op(n).region(0);
        rw.inline_region(r.region, nr);
        let v = rw.ssa().op(n).result(0);
        rw.replace(op, &[v]);
        rw.replace(u.op, &[v]);
        true
    }
}

/// 切片的步长都是 1
fn unit_strides(rw: &Rewriter<'_, '_>, s: &tensor::ExtractSliceOp) -> bool {
    mixed(&s.static_strides, &s.strides).iter().all(|&b| bound_int(rw, b) == Some(1))
}

/// 有填充的维：高或低填充量不确定为 0（MLIR 的 `getPaddedDims`）
fn padded_dims(rw: &Rewriter<'_, '_>, p: &tensor::PadOp) -> Vec<bool> {
    let (low, high) = (mixed(&p.static_low, &p.low), mixed(&p.static_high, &p.high));
    low.iter().zip(&high).map(|(&l, &h)| bound_int(rw, l) != Some(0) || bound_int(rw, h) != Some(0)).collect()
}

/// `pad(extract_slice(pad(extract_slice(x))))`，两层只在不相交的维上做高位同值填充：合成一层切片 + 一层填充（MLIR 的
/// `FoldOrthogonalPaddings`）
struct FoldOrthogonalPaddings;

impl<'a> Rule<'a> for FoldOrthogonalPaddings {
    type Root = tensor::PadOp;

    fn rewrite(&self, r: &tensor::PadOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(inner_slice) = rw.ssa().value(r.source).defining::<tensor::ExtractSliceOp>() else { return false };
        let Some(outer_pad) = rw.ssa().value(inner_slice.source).defining::<tensor::PadOp>().filter(|p| !p.nofold) else {
            return false;
        };
        let Some(outer_slice) = rw.ssa().value(outer_pad.source).defining::<tensor::ExtractSliceOp>() else { return false };
        let Some(rank) = tensor_shape(rw.ssa().value(r.source).ty()).map(|s| s.len()) else { return false };
        if tensor_shape(rw.ssa().value(outer_slice.source).ty()).map(|s| s.len()) != Some(rank) {
            return false;
        }
        if !unit_strides(rw, &inner_slice) || !unit_strides(rw, &outer_slice) {
            return false;
        }
        if !all_zero(rw, &mixed(&r.static_low, &r.low)) || !all_zero(rw, &mixed(&outer_pad.static_low, &outer_pad.low)) {
            return false;
        }
        let (Some(iv), Some(ov)) = (constant_padding_value(rw, r), constant_padding_value(rw, &outer_pad)) else {
            return false;
        };
        match (rw.behaviors().fold().constant_attr(rw.ctx(), rw.ssa(), iv), rw.behaviors().fold().constant_attr(rw.ctx(), rw.ssa(), ov)) {
            (Some(a), Some(b)) if a == b => {}
            _ => return false,
        }
        let (inner_dims, outer_dims) = (padded_dims(rw, r), padded_dims(rw, &outer_pad));
        if inner_dims.iter().zip(&outer_dims).any(|(&a, &b)| a && b) {
            return false;
        }
        let (io, oo) = (mixed(&inner_slice.static_offsets, &inner_slice.offsets), mixed(&outer_slice.static_offsets, &outer_slice.offsets));
        let mut offsets = Vec::with_capacity(rank);
        for i in 0..rank {
            if !inner_dims[i] && bound_int(rw, io[i]) == Some(0) {
                offsets.push(oo[i]);
            } else if !outer_dims[i] && bound_int(rw, oo[i]) == Some(0) {
                offsets.push(io[i]);
            } else {
                return false;
            }
        }
        let (is, os) = (mixed(&inner_slice.static_sizes, &inner_slice.sizes), mixed(&outer_slice.static_sizes, &outer_slice.sizes));
        let Some(inner_src) = tensor_shape(rw.ssa().value(inner_slice.source).ty()) else { return false };
        let mut sizes = is.clone();
        for i in 0..rank {
            if !outer_dims[i] {
                continue;
            }
            if bound_int(rw, is[i]) != Some(inner_src[i]) {
                return false;
            }
            sizes[i] = os[i];
        }
        let (ih, oh) = (mixed(&r.static_high, &r.high), mixed(&outer_pad.static_high, &outer_pad.high));
        let high: Vec<Bound> = (0..rank)
            .map(|i| {
                if outer_dims[i] {
                    oh[i]
                } else if inner_dims[i] {
                    ih[i]
                } else {
                    Bound::Index(0)
                }
            })
            .collect();
        // 新切片：类型按大小推出（不降秩）
        let static_sizes: Vec<i64> = sizes.iter().map(|b| if let Bound::Index(k) = b { *k } else { DYNAMIC }).collect();
        let elem = rw.ssa().value(outer_slice.source).ty().element_type().clone().into_static();
        let (offsets, static_offsets) = split(&offsets);
        let (sz, static_sz) = split(&sizes);
        let s = rw.create(
            &tensor::ExtractSliceOp {
                source: outer_slice.source,
                offsets,
                sizes: sz,
                strides: inner_slice.strides.clone(),
                static_offsets,
                static_sizes: static_sz,
                static_strides: inner_slice.static_strides.clone(),
                result: rw.ssa().interners().legacy_ty(&Type::tensor(&static_sizes, elem)),
                ..Default::default()
            },
            op,
        );
        let sv = rw.ssa().op(s).result(0);
        let n = create_pad(rw, sv, &mixed(&r.static_low, &r.low), &high, r.nofold, rw.ssa().interners().legacy_type(r.result).clone(), op);
        let nr = rw.ssa().op(n).region(0);
        rw.inline_region(r.region, nr);
        let v = rw.ssa().op(n).result(0);
        rw.replace(op, &[v]);
        true
    }
}

/// 常量的动态填充量并进静态数组，推出更静态的结果类型，再 `cast` 回原类型（MLIR 的 `FoldStaticPadding`）
struct FoldStaticPadding;

impl<'a> Rule<'a> for FoldStaticPadding {
    type Root = tensor::PadOp;

    fn rewrite(&self, r: &tensor::PadOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let (Some(input), Some(output)) = (tensor_shape(rw.ssa().value(r.source).ty()), tensor_shape(rw.ssa().interners().legacy_type(r.result))) else {
            return false;
        };
        let (Some(mut low), Some(mut high)) = (r.static_low.ints(), r.static_high.ints()) else {
            return false;
        };
        if input.len() != output.len() || input.len() != low.len() || input.len() != high.len() {
            return false;
        }
        // 常量操作数并进静态数组；不是常量的留下
        let fill = |stat: &mut [i64], dynamic: &[ValueId], rw: &Rewriter<'_, '_>| -> Vec<ValueId> {
            let mut rest = Vec::new();
            let mut it = dynamic.iter();
            for s in stat.iter_mut().filter(|s| **s == DYNAMIC) {
                let Some(&v) = it.next() else { break };
                match rw.behaviors().fold().constant_of(rw.ctx(), rw.ssa(), v).and_then(|k| k.scalar_i64()) {
                    Some(k) => *s = k,
                    None => rest.push(v),
                }
            }
            rest
        };
        let new_low = fill(&mut low, &r.low, rw);
        let new_high = fill(&mut high, &r.high, rw);
        let out: Vec<i64> = (0..input.len())
            .map(|i| {
                if output[i] != DYNAMIC {
                    output[i]
                } else if low[i] == DYNAMIC || high[i] == DYNAMIC || input[i] == DYNAMIC {
                    DYNAMIC
                } else {
                    input[i] + low[i] + high[i]
                }
            })
            .collect();
        if out == output || out.iter().all(|&x| x == DYNAMIC) {
            return false;
        }
        let elem = rw.ssa().interners().legacy_type(r.result).element_type().clone();
        let mut lv = new_low.into_iter();
        let mut hv = new_high.into_iter();
        let low: Option<Vec<Bound>> = low.iter().map(|&x| if x == DYNAMIC { lv.next().map(Bound::Value) } else { Some(Bound::Index(x)) }).collect();
        let high: Option<Vec<Bound>> = high.iter().map(|&x| if x == DYNAMIC { hv.next().map(Bound::Value) } else { Some(Bound::Index(x)) }).collect();
        let (Some(low), Some(high)) = (low, high) else { return false };
        let n = create_pad(rw, r.source, &low, &high, r.nofold, Type::tensor(&out, elem), op);
        let nr = rw.ssa().op(n).region(0);
        rw.clone_region(r.region, nr, &mut Mapping::default());
        let v = rw.ssa().op(n).result(0);
        let dest_ty = rw.ssa().interners().legacy_ty(rw.ssa().interners().legacy_type(r.result));
        let v = rw.create_value(&tensor::CastOp { source: v, dest: dest_ty, ..Default::default() }, op);
        rw.replace(op, &[v]);
        true
    }
}

/// 两个填充量相加：组合后折叠的 `d0 + d1`（MLIR 的 `makeComposedFoldedAffineApply`），在 `before` 前建
fn add_padding(rw: &mut Rewriter<'_, '_>, a: Bound, b: Bound, before: OpId) -> Bound {
    let ofr = |rw: &Rewriter<'_, '_>, x: Bound| match bound_int(rw, x) {
        Some(k) => Ofr::C(k),
        None => match x {
            Bound::Value(v) => Ofr::V(v),
            Bound::Index(k) => Ofr::C(k),
        },
    };
    let (x, y) = (ofr(rw, a), ofr(rw, b));
    let map = AffineMap { dims: 2, syms: 0, results: alloc::vec![AffineExpr::Dim(0).add(AffineExpr::Dim(1))] };
    match ComposedApply::new(rw, before).apply(&map, &[x, y]) {
        Ofr::C(k) => Bound::Index(k),
        Ofr::V(v) => Bound::Value(v),
    }
}

/// `pad(pad(x))`，两层都可折、填充值是同一个常量值：合成一层，填充量相加（MLIR 的 `FoldConsecutiveConstantPadding`）
struct FoldConsecutiveConstantPadding;

impl<'a> Rule<'a> for FoldConsecutiveConstantPadding {
    type Root = tensor::PadOp;

    fn rewrite(&self, r: &tensor::PadOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if r.nofold {
            return false;
        }
        let Some(p) = rw.ssa().value(r.source).defining::<tensor::PadOp>().filter(|p| !p.nofold) else { return false };
        match (constant_padding_value(rw, r), constant_padding_value(rw, &p)) {
            (Some(a), Some(b)) if a == b => {}
            _ => return false,
        }
        let (ch, ph) = (mixed(&r.static_high, &r.high), mixed(&p.static_high, &p.high));
        let (cl, pl) = (mixed(&r.static_low, &r.low), mixed(&p.static_low, &p.low));
        if ch.len() != ph.len() || cl.len() != pl.len() {
            return false;
        }
        let high: Vec<Bound> = ch.into_iter().zip(ph).map(|(x, y)| add_padding(rw, x, y, op)).collect();
        let low: Vec<Bound> = cl.into_iter().zip(pl).map(|(x, y)| add_padding(rw, x, y, op)).collect();
        let n = create_pad(rw, p.source, &low, &high, r.nofold, rw.ssa().interners().legacy_type(r.result).clone(), op);
        let nr = rw.ssa().op(n).region(0);
        rw.inline_region(r.region, nr);
        let v = rw.ssa().op(n).result(0);
        rw.replace(op, &[v]);
        true
    }
}
