//! `memref.expand_shape` / `memref.collapse_shape` 的规范化规则（MLIR `MemRefOps.cpp` 与 `ReshapeOpsUtils.h`）：
//! 连续同向的重排合成一个、展开与折叠相互抵消或合成（都要求恒等布局；expand∘collapse 不是恒等布局时退成
//! 静态形状间的 `memref.cast`）、吸收可并的 `memref.cast`（结果类型变了再 cast 回去）。

use alloc::vec::Vec;

use mlircontext::{Dim, IntoStatic, MemRefType, OpId, Type, ValueId};
use mlirformat::dialects::memref;

use super::super::bufferize::ViewTypes;
use super::super::fold::cast_foldable_into_consumer;
use super::super::region_branch::Bound;
use super::bounds::{bound_int, mixed, split, DYNAMIC};
use super::reshape_compose::ReshapeCompose;
use super::tensor_reshape::{collapsing_groups, compose, groups, groups_attr};
use super::{Rewriter, Rule, RuleTable};

pub(super) fn register(t: &mut RuleTable) {
    t.add(ComposeExpandOfExpand);
    t.add(ComposeExpandOfCollapse);
    t.add(ExpandShapeOpMemRefCastFolder);
    t.add(ComposeCollapseOfCollapse);
    t.add(ComposeCollapseOfExpand);
    t.add(CollapseShapeOpMemRefCastFolder);
}

/// memref 重排 op 的构造与类型判断
struct MemReshape;

impl MemReshape {
    /// 写了非恒等布局（上游 `hasNonIdentityLayout`）
    fn non_identity(ty: &Type<'_>) -> bool {
        MemRefType::try_from(ty).is_ok() && !ViewTypes::identity(ty)
    }

    /// 形状（动态为 `DYNAMIC`）
    fn shape(ty: &Type<'_>) -> Option<Vec<i64>> {
        Some(ty.shape()?.iter().map(|d| if let Dim::Static(n) = d { *n } else { DYNAMIC }).collect())
    }

    fn expand(rw: &mut Rewriter<'_, '_>, src: ValueId, gs: &[Vec<usize>], shape: &[Bound], result: Type<'static>, before: OpId) -> ValueId {
        let (output_shape, static_output_shape) = split(shape);
        rw.create_value(&memref::ExpandShapeOp { src, output_shape, reassociation: groups_attr(gs), static_output_shape, result: rw.ssa().interners().legacy_ty(&result), ..Default::default() }, before)
    }

    fn collapse(rw: &mut Rewriter<'_, '_>, src: ValueId, gs: &[Vec<usize>], result: Type<'static>, before: OpId) -> ValueId {
        rw.create_value(&memref::CollapseShapeOp { src, reassociation: groups_attr(gs), result: rw.ssa().interners().legacy_ty(&result), ..Default::default() }, before)
    }

    fn cast(rw: &mut Rewriter<'_, '_>, v: ValueId, ty: Type<'static>, before: OpId) -> ValueId {
        rw.create_value(&memref::CastOp { source: v, dest: rw.ssa().interners().legacy_ty(&ty), ..Default::default() }, before)
    }
}

/// `expand(expand(x))` → 一个 `expand`
struct ComposeExpandOfExpand;

impl<'a> Rule<'a> for ComposeExpandOfExpand {
    type Root = memref::ExpandShapeOp;

    fn rewrite(&self, r: &memref::ExpandShapeOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(inner) = rw.ssa().value(r.src).defining::<memref::ExpandShapeOp>() else { return false };
        let ssa = rw.ssa();
        if MemReshape::non_identity(ssa.value(inner.src).ty()) || MemReshape::non_identity(ssa.value(r.src).ty()) || MemReshape::non_identity(rw.ssa().interners().legacy_type(r.result)) {
            return false;
        }
        let (Some(a), Some(b)) = (groups(&inner.reassociation), groups(&r.reassociation)) else { return false };
        let Some(gs) = compose(&a, &b) else { return false };
        let shape = mixed(&r.static_output_shape, &r.output_shape);
        let v = MemReshape::expand(rw, inner.src, &gs, &shape, rw.ssa().interners().legacy_type(r.result).clone(), op);
        rw.replace(op, &[v]);
        true
    }
}

/// `collapse(collapse(x))` → 一个 `collapse`
struct ComposeCollapseOfCollapse;

impl<'a> Rule<'a> for ComposeCollapseOfCollapse {
    type Root = memref::CollapseShapeOp;

    fn rewrite(&self, r: &memref::CollapseShapeOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(inner) = rw.ssa().value(r.src).defining::<memref::CollapseShapeOp>() else { return false };
        let ssa = rw.ssa();
        if MemReshape::non_identity(ssa.value(inner.src).ty()) || MemReshape::non_identity(ssa.value(r.src).ty()) || MemReshape::non_identity(rw.ssa().interners().legacy_type(r.result)) {
            return false;
        }
        let (Some(a), Some(b)) = (groups(&inner.reassociation), groups(&r.reassociation)) else { return false };
        let Some(gs) = compose(&a, &b) else { return false };
        let v = MemReshape::collapse(rw, inner.src, &gs, rw.ssa().interners().legacy_type(r.result).clone(), op);
        rw.replace(op, &[v]);
        true
    }
}

/// `collapse(expand(x))`：合成一个 `collapse` / `expand`，秩不变时是 `cast`
struct ComposeCollapseOfExpand;

impl<'a> Rule<'a> for ComposeCollapseOfExpand {
    type Root = memref::CollapseShapeOp;

    fn rewrite(&self, r: &memref::CollapseShapeOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(e) = rw.ssa().value(r.src).defining::<memref::ExpandShapeOp>() else { return false };
        let src_ty = rw.ssa().value(e.src).ty().clone().into_static();
        if MemReshape::non_identity(rw.ssa().value(r.src).ty()) || MemReshape::non_identity(&src_ty) || MemReshape::non_identity(rw.ssa().interners().legacy_type(e.result)) || src_ty == rw.ssa().interners().legacy_type(r.result).clone() {
            return false;
        }
        let (Some(src), Some(res), Some(eg), Some(cg)) = (MemReshape::shape(&src_ty), MemReshape::shape(rw.ssa().interners().legacy_type(r.result)), groups(&e.reassociation), groups(&r.reassociation)) else {
            return false;
        };
        let (higher, lower) = if src.len() > res.len() { (&eg, &cg) } else { (&cg, &eg) };
        let Some(composed) = ReshapeCompose::collapse_of_expand(higher, lower) else { return false };
        let v = if src.len() > res.len() {
            MemReshape::collapse(rw, e.src, &composed, rw.ssa().interners().legacy_type(r.result).clone(), op)
        } else if src.len() < res.len() {
            let orig = mixed(&e.static_output_shape, &e.output_shape);
            let Some(shape) = ReshapeCompose::collapsed_shape(rw, &orig, &cg, op) else { return false };
            MemReshape::expand(rw, e.src, &composed, &shape, rw.ssa().interners().legacy_type(r.result).clone(), op)
        } else {
            MemReshape::cast(rw, e.src, rw.ssa().interners().legacy_type(r.result).clone(), op)
        };
        rw.replace(op, &[v]);
        true
    }
}

/// `expand(collapse(x))`：组内形状一致时合成一个 `collapse` / `expand`；不是恒等布局时只在静态形状能 cast 时换成 `cast`
struct ComposeExpandOfCollapse;

impl<'a> Rule<'a> for ComposeExpandOfCollapse {
    type Root = memref::ExpandShapeOp;

    fn rewrite(&self, r: &memref::ExpandShapeOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(c) = rw.ssa().value(r.src).defining::<memref::CollapseShapeOp>() else { return false };
        let src_ty = rw.ssa().value(c.src).ty().clone().into_static();
        let (Some(src), Some(res)) = (MemReshape::shape(&src_ty), MemReshape::shape(rw.ssa().interners().legacy_type(r.result))) else { return false };
        if MemReshape::non_identity(rw.ssa().value(r.src).ty()) || MemReshape::non_identity(&src_ty) || MemReshape::non_identity(rw.ssa().interners().legacy_type(c.result)) {
            // 上游 `CastOp::areCastCompatible`：元素、内存空间、秩相同，各维相同或一边动态（布局另比）
            let compatible = src.len() == res.len()
                && !src.contains(&DYNAMIC)
                && src_ty.element_type() == rw.ssa().interners().legacy_type(r.result).element_type()
                && src.iter().zip(&res).all(|(&a, &b)| a == b || b == DYNAMIC)
                && MemRefType::try_from(&src_ty).ok().map(|m| m.memory_space().cloned()) == MemRefType::try_from(rw.ssa().interners().legacy_type(r.result)).ok().map(|m| m.memory_space().cloned());
            if !compatible {
                return false;
            }
            let v = MemReshape::cast(rw, c.src, rw.ssa().interners().legacy_type(r.result).clone(), op);
            rw.replace(op, &[v]);
            return true;
        }
        let (Some(cg), Some(eg)) = (groups(&c.reassociation), groups(&r.reassociation)) else { return false };
        if src.len() == res.len() {
            return false;
        }
        let v = if src.len() > res.len() {
            let Some(gs) = collapsing_groups(&cg, &eg, &src, &res) else { return false };
            MemReshape::collapse(rw, c.src, &gs, rw.ssa().interners().legacy_type(r.result).clone(), op)
        } else {
            let Some(gs) = collapsing_groups(&eg, &cg, &res, &src) else { return false };
            let shape = mixed(&r.static_output_shape, &r.output_shape);
            MemReshape::expand(rw, c.src, &gs, &shape, rw.ssa().interners().legacy_type(r.result).clone(), op)
        };
        rw.replace(op, &[v]);
        true
    }
}

/// `expand(cast(x))`：可并的 cast 吸收进来，常量输出大小并进静态形状；各组动态与否不能变
struct ExpandShapeOpMemRefCastFolder;

impl<'a> Rule<'a> for ExpandShapeOpMemRefCastFolder {
    type Root = memref::ExpandShapeOp;

    fn rewrite(&self, r: &memref::ExpandShapeOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(source) = cast_foldable_into_consumer(rw.ssa(), r.src) else { return false };
        let Some(gs) = groups(&r.reassociation) else { return false };
        let mut shape = mixed(&r.static_output_shape, &r.output_shape);
        let mut sizes = Vec::with_capacity(shape.len());
        for b in shape.iter_mut() {
            match bound_int(rw, *b) {
                Some(n) => {
                    *b = Bound::Index(n);
                    sizes.push(n);
                }
                None => sizes.push(DYNAMIC),
            }
        }
        let src_ty = rw.ssa().value(source).ty().clone().into_static();
        let Some(src_shape) = MemReshape::shape(&src_ty) else { return false };
        for (i, g) in gs.iter().enumerate() {
            let Some(&first) = g.first() else { continue };
            let dynamic = sizes[first..first + g.len()].contains(&DYNAMIC);
            if (src_shape.get(i) == Some(&DYNAMIC)) != dynamic {
                return false;
            }
        }
        let Some(ty) = ViewTypes::expanded(&src_ty, &sizes, &gs) else { return false };
        if ty == rw.ssa().interners().legacy_type(r.result).clone() {
            let new = memref::ExpandShapeOp { src: source, ..r.clone() };
            rw.update(op, &new);
            return true;
        }
        let n = MemReshape::expand(rw, source, &gs, &shape, ty, op);
        let v = MemReshape::cast(rw, n, rw.ssa().interners().legacy_type(r.result).clone(), op);
        rw.replace(op, &[v]);
        true
    }
}

/// `collapse(cast(x))`：可并的 cast 吸收进来，结果类型按 cast 的源重算
struct CollapseShapeOpMemRefCastFolder;

impl<'a> Rule<'a> for CollapseShapeOpMemRefCastFolder {
    type Root = memref::CollapseShapeOp;

    fn rewrite(&self, r: &memref::CollapseShapeOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(source) = cast_foldable_into_consumer(rw.ssa(), r.src) else { return false };
        let Some(gs) = groups(&r.reassociation) else { return false };
        let src_ty = rw.ssa().value(source).ty().clone().into_static();
        let Some(ty) = ViewTypes::collapsed(&src_ty, &gs) else { return false };
        if ty == rw.ssa().interners().legacy_type(r.result).clone() {
            let new = memref::CollapseShapeOp { src: source, ..r.clone() };
            rw.update(op, &new);
            return true;
        }
        let n = MemReshape::collapse(rw, source, &gs, ty, op);
        let v = MemReshape::cast(rw, n, rw.ssa().interners().legacy_type(r.result).clone(), op);
        rw.replace(op, &[v]);
        true
    }
}
