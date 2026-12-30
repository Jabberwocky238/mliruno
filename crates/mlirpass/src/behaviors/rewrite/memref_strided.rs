//! `memref.reinterpret_cast` / `memref.extract_strided_metadata` 的规范化（MLIR `MemRefOps.cpp`）：
//!
//! - `reinterpret_cast(extract_strided_metadata(x))`：偏移 / 大小 / 步长原样拼回时就是 `x`（类型不同时 `cast`），
//!   否则直接以 `x` 为源（`ReinterpretCastOpExtractStridedMetadataFolder`）。
//! - `reinterpret_cast` 的偏移 / 大小 / 步长取结果类型里的静态值或常量，新建更静态的再 `cast` 回去；负的偏移 / 大小
//!   不并（`ReinterpretCastOpConstantFolder`）。
//! - `extract_strided_metadata` 的偏移 / 大小 / 步长结果在源类型里是静态的，用处改成常量（上游的 `fold`）。

use mlircontext::AttrTrait;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, Dim, OpId, ShapedKind, Ty, TypeData};
use mlirformat::{Shaped, StridedLayout};
use mlirformat::dialects::{arith, memref};

use crate::behaviors::fold::strides_and_offset;
use crate::behaviors::region_branch::Bound;
use super::bounds::{bound_int, mixed, split, DYNAMIC};
use super::{Rewriter, Rule, RuleTable};

pub(super) fn register(t: &mut RuleTable) {
    t.add(ReinterpretCastOpExtractStridedMetadataFolder);
    t.add(ReinterpretCastOpConstantFolder);
    t.add(ExtractStridedMetadataConstants);
}

/// 偏移 / 大小 / 步长的常量化（上游 `constifyIndexValues`）：类型里静态的取类型的值，否则常量值取常量，其余不变
struct Constified {
    offset: Bound,
    sizes: Vec<Bound>,
    strides: Vec<Bound>,
}

impl Constified {
    fn constify(rw: &Rewriter<'_, '_>, values: &[Bound], consts: &[i64]) -> Vec<Bound> {
        values
            .iter()
            .zip(consts)
            .map(|(&b, &c)| {
                if c != DYNAMIC {
                    Bound::Index(c)
                } else {
                    bound_int(rw, b).map_or(b, Bound::Index)
                }
            })
            .collect()
    }

    /// 按类型 `ty`（形状、步长、偏移）常量化 `offset` / `sizes` / `strides`
    fn of(rw: &Rewriter<'_, '_>, ty: Ty, offset: Bound, sizes: &[Bound], strides: &[Bound]) -> Option<Self> {
        let ctx = rw.ctx();
        let shape: Vec<i64> = Shaped::of(ty, ctx).and_then(|s| s.shape)?.iter().map(|d| if let Dim::Static(n) = d { n } else { &DYNAMIC }).copied().collect();
        let (st, off) = strides_and_offset(ctx, ty)?;
        if shape.len() != sizes.len() || st.len() != strides.len() {
            return None;
        }
        Some(Self { offset: Self::constify(rw, &[offset], &[off])[0], sizes: Self::constify(rw, sizes, &shape), strides: Self::constify(rw, strides, &st) })
    }

    fn statics(&self) -> usize {
        core::iter::once(&self.offset).chain(&self.sizes).chain(&self.strides).filter(|b| matches!(b, Bound::Index(_))).count()
    }
}

struct ReinterpretCastOpExtractStridedMetadataFolder;

impl<'a> Rule<'a> for ReinterpretCastOpExtractStridedMetadataFolder {
    type Root = memref::ReinterpretCastOp;

    fn rewrite(&self, r: &memref::ReinterpretCastOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(def) = rw.ssa().value(r.source).defining_op() else { return false };
        let Some(em) = rw.ssa().op(def).get::<memref::ExtractStridedMetadataOp>() else { return false };
        let results: Vec<Bound> = rw.ssa().op(def).results().iter().map(|&v| Bound::Value(v)).collect();
        let rank = em.sizes.len();
        let src_ty = rw.ssa().value(em.source).ty();
        let Some(meta) = Constified::of(rw, src_ty, results[1], &results[2..2 + rank], &results[2 + rank..]) else { return false };
        let offsets = mixed(ctx, r.static_offsets, &r.offsets);
        let Some(&offset) = offsets.first() else { return false };
        let Some(cast) = Constified::of(rw, r.result, offset, &mixed(ctx, r.static_sizes, &r.sizes), &mixed(ctx, r.static_strides, &r.strides)) else { return false };
        let noop = meta.strides == cast.strides && meta.sizes == cast.sizes && meta.offset == cast.offset;
        if !noop {
            rw.update(op, &memref::ReinterpretCastOp { source: em.source, ..r.clone() });
            return true;
        }
        let dest_ty = r.result;
        let v = if src_ty == r.result { em.source } else { rw.create_value(&memref::CastOp { source: em.source, dest: dest_ty, ..Default::default() }, op) };
        rw.replace(op, &[v]);
        true
    }
}

struct ReinterpretCastOpConstantFolder;

impl<'a> Rule<'a> for ReinterpretCastOpConstantFolder {
    type Root = memref::ReinterpretCastOp;

    fn rewrite(&self, r: &memref::ReinterpretCastOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let offsets = mixed(ctx, r.static_offsets, &r.offsets);
        let sizes = mixed(ctx, r.static_sizes, &r.sizes);
        let strides = mixed(ctx, r.static_strides, &r.strides);
        let Some(&offset) = offsets.first() else { return false };
        let before = core::iter::once(&offset).chain(&sizes).chain(&strides).filter(|b| matches!(b, Bound::Index(_))).count();
        let Some(mut c) = Constified::of(rw, r.result, offset, &sizes, &strides) else { return false };
        if matches!(c.offset, Bound::Index(n) if n < 0) {
            c.offset = offset;
        }
        for (s, &orig) in c.sizes.iter_mut().zip(&sizes) {
            if matches!(s, Bound::Index(n) if *n < 0) {
                *s = orig;
            }
        }
        if c.statics() == before {
            return false;
        }
        // 推断的结果类型：静态大小、`strided<步长, offset>` 布局、源的内存空间（上游 `ReinterpretCastOp::build`）
        let stat = |b: &Bound| if let Bound::Index(n) = b { *n } else { DYNAMIC };
        let Some(src) = Shaped::memref(rw.ssa().value(r.source).ty(), ctx) else { return false };
        let space = src.memory_space(ctx);
        let layout = StridedLayout { strides: c.strides.iter().map(stat).collect(), offset: stat(&c.offset) };
        let shape: Vec<Dim> = c.sizes.iter().map(|b| if let Bound::Index(n) = b { Dim::Static(*n) } else { Dim::Dynamic }).collect();
        let mut extras: Vec<Attr> = alloc::vec![layout.attr(ctx)];
        extras.extend(space);
        let ty = ctx.ty(TypeData::Shaped { kind: ShapedKind::MemRef, shape: Some(shape.into()), elem: ctx.elem(r.result), extras: extras.into() });
        let (offsets, static_offsets) = split(ctx, &[c.offset]);
        let (sizes, static_sizes) = split(ctx, &c.sizes);
        let (strides, static_strides) = split(ctx, &c.strides);
        let result_ty = ty;
        let n = rw.create_value(&memref::ReinterpretCastOp { source: r.source, offsets, sizes, strides, static_offsets, static_sizes, static_strides, result: result_ty, ..Default::default() }, op);
        let dest_ty = r.result;
        let v = rw.create_value(&memref::CastOp { source: n, dest: dest_ty, ..Default::default() }, op);
        rw.replace(op, &[v]);
        true
    }
}

pub(crate) struct ExtractStridedMetadataConstants;

impl<'a> Rule<'a> for ExtractStridedMetadataConstants {
    type Root = memref::ExtractStridedMetadataOp;

    fn rewrite(&self, r: &memref::ExtractStridedMetadataOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let results = rw.ssa().op(op).results().to_vec();
        let rank = r.sizes.len();
        let as_bounds: Vec<Bound> = results.iter().map(|&v| Bound::Value(v)).collect();
        let src_ty = rw.ssa().value(r.source).ty();
        let Some(c) = Constified::of(rw, src_ty, as_bounds[1], &as_bounds[2..2 + rank], &as_bounds[2 + rank..]) else { return false };
        let mut changed = false;
        for (&v, b) in results[1..].iter().zip(core::iter::once(c.offset).chain(c.sizes).chain(c.strides)) {
            // 没有用处的不物化常量，免得驱动来回改
            let Bound::Index(n) = b else { continue };
            if !rw.ssa().value(v).has_uses() {
                continue;
            }
            let k = rw.create_value(&arith::Constant { value: ctx.attr(AttrData::int(n as i128, Some(Ty::INDEX))), result: Ty::INDEX, ..Default::default() }, op);
            rw.replace_all_uses(v, k);
            changed = true;
        }
        changed
    }
}
