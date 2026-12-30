//! 把读写的下标折过 memref 别名 op（subview / expand_shape / collapse_shape），供 `fold-memref-alias-ops` 与
//! `affine-fold-memref-alias-ops` 共用（上游 `resolveIndicesIntoOpWithOffsetsAndStrides`、
//! `resolveSourceIndicesExpandShape` / `CollapseShape`，仿射版另有 `expandToUnderlyingIndices`）。

use alloc::vec::Vec;

use mlircontext::{Attr, Dim, OpId, Ty, ValueId, Context, AttrTrait};
use mlirformat::{AffineExpr, AffineMap, Shaped};
use mlirformat::dialects::{affine, memref};

use crate::RuleRewriter;
use crate::passes::affine_apply::{ComposedApply, Ofr};
use super::{Reassociation, StridedMetadata, SubViewParts};

/// 在 `before`（被改写的读写 op）之前建 op
pub(crate) struct AliasFolder<'r, 's, 'a> {
    b: ComposedApply<'r, 's, 'a>,
}

impl<'r, 's, 'a> AliasFolder<'r, 's, 'a> {
    pub(crate) fn new(rw: &'r mut RuleRewriter<'s, 'a>, before: OpId) -> Self {
        Self { b: ComposedApply::new(rw, before) }
    }

    pub(crate) fn rw(&mut self) -> &mut RuleRewriter<'s, 'a> {
        self.b.rw()
    }

    /// 别名 op 的源与折过去的下标；`memref` 不是 subview / expand_shape / collapse_shape 时没有
    pub(crate) fn resolve(&mut self, ctx: &Context, memref: ValueId, map: Attr, indices: &[ValueId]) -> Option<(ValueId, Vec<ValueId>)> {
        let ssa = self.b.rw().ssa();
        let d = ssa.value(memref).defining_op()?;
        let op = ssa.op(d);
        if let Some(x) = op.get::<memref::SubViewOp>() {
            let idx = self.expand_indices(ctx, map, indices)?;
            return Some((x.source, self.through_subview(ctx, &x, &idx)?));
        }
        if let Some(x) = op.get::<memref::ExpandShapeOp>() {
            let idx = self.expand_indices(ctx, map, indices)?;
            return Some((x.src, self.through_expand(ctx, &x, &idx, true)?));
        }
        if let Some(x) = op.get::<memref::CollapseShapeOp>() {
            let idx = self.expand_indices(ctx, map, indices)?;
            return Some((x.src, self.through_collapse(ctx, &x, &idx, true)?));
        }
        None
    }

    /// 上游 `expandToUnderlyingIndices`：把映射的每个结果算成一个下标值
    fn expand_indices(&mut self, ctx: &Context, map: Attr, indices: &[ValueId]) -> Option<Vec<ValueId>> {
        let map = AffineMap::of(map, ctx)?;
        let ofrs: Vec<Ofr> = indices.iter().map(|&v| Ofr::V(v)).collect();
        let mut out = Vec::with_capacity(map.results.len());
        for r in &map.results {
            let sub = AffineMap { dims: map.dims, syms: map.syms, results: alloc::vec![r.clone()] };
            let x = self.b.apply(ctx, &sub, &ofrs);
            out.push(self.b.value(ctx, x));
        }
        Some(out)
    }

    /// 上游 `resolveIndicesIntoOpWithOffsetsAndStrides`：`offset + index * stride`，降掉的维下标为 0
    pub(crate) fn through_subview(&mut self, ctx: &Context, x: &memref::SubViewOp, indices: &[ValueId]) -> Option<Vec<ValueId>> {
        let parts = SubViewParts::of(self.b.rw().ssa(), x)?;
        let dropped = parts.dropped_dims();
        let mut it = indices.iter();
        let full: Vec<Ofr> = (0..parts.offsets.len()).map(|d| if dropped.contains(&d) { Some(Ofr::C(0)) } else { it.next().map(|&v| Ofr::V(v)) }).collect::<Option<_>>()?;
        let map = AffineMap { dims: 0, syms: 3, results: alloc::vec![AffineExpr::Sym(0).add(AffineExpr::Sym(1).mul(AffineExpr::Sym(2)))] };
        let mut out = Vec::with_capacity(full.len());
        for ((&off, &idx), &st) in parts.offsets.iter().zip(&full).zip(&parts.strides) {
            let r = self.b.apply(ctx, &map, &[off, idx, st]);
            out.push(self.b.value(ctx, r));
        }
        Some(out)
    }

    fn create(&mut self, t: &impl mlircontext::Op) -> OpId {
        let before = self.b.before();
        self.b.rw().create(t, before)
    }

    /// 上游 `resolveSourceIndicesExpandShape`：多维的组线性化成一个下标（`inbounds` 时标 `disjoint`）
    pub(crate) fn through_expand(&mut self, ctx: &Context, x: &memref::ExpandShapeOp, indices: &[ValueId], inbounds: bool) -> Option<Vec<ValueId>> {
        let shape = Ofr::mixed_attr(ctx, x.static_output_shape, &x.output_shape);
        let groups = Reassociation::parse(ctx, x.reassociation)?;
        let mut out = Vec::with_capacity(groups.groups().len());
        for group in groups.groups() {
            if let [d] = group[..] {
                out.push(*indices.get(d)?);
                continue;
            }
            let basis: Vec<Ofr> = group.iter().map(|&d| shape.get(d).copied()).collect::<Option<_>>()?;
            let (dynamic_basis, static_basis) = Ofr::split(ctx, &basis);
            let multi_index = group.iter().map(|&d| indices.get(d).copied()).collect::<Option<_>>()?;
            let o = self.create(&affine::LinearizeIndexOp { multi_index, dynamic_basis, static_basis, disjoint: inbounds, linear_index: Ty::INDEX, ..Default::default() });
            out.push(self.b.rw().ssa().op(o).results()[0]);
        }
        Some(out)
    }

    /// 上游 `resolveSourceIndicesCollapseShape`：先取源的元数据，多维的组反线性化；
    /// 不知道是否在界内时去掉组的第一维（没有外界）
    pub(crate) fn through_collapse(&mut self, ctx: &Context, x: &memref::CollapseShapeOp, indices: &[ValueId], inbounds: bool) -> Option<Vec<ValueId>> {
        let src_ty = self.b.rw().ty_of(x.src);
        let (meta, rank) = StridedMetadata::op(self.b.rw().ssa(), x.src, src_ty)?;
        let m = self.create(&meta);
        // 上游 `getConstifiedMixedSizes`：静态维取常量
        let shape: Vec<Dim> = Shaped::memref(src_ty, ctx)?.shape?.to_vec();
        let sizes: Vec<Ofr> = (0..rank).map(|i| if let Dim::Static(n) = shape[i] { Ofr::C(n) } else { Ofr::V(self.b.rw().ssa().op(m).results()[2 + i]) }).collect();
        let groups = Reassociation::parse(ctx, x.reassociation)?;
        let mut out = Vec::new();
        for (&index, group) in indices.iter().zip(groups.groups()) {
            if group.len() == 1 {
                out.push(index);
                continue;
            }
            let basis: Vec<Ofr> = group.iter().skip(usize::from(!inbounds)).map(|&d| sizes.get(d).copied()).collect::<Option<_>>()?;
            let (dynamic_basis, static_basis) = Ofr::split(ctx, &basis);
            let o = self.create(&affine::DelinearizeIndexOp { linear_index: index, dynamic_basis, static_basis, multi_index: alloc::vec![Ty::INDEX; group.len()], ..Default::default() });
            out.extend_from_slice(self.b.rw().ssa().op(o).results());
        }
        if groups.groups().is_empty() {
            for _ in 0..rank {
                let z = self.b.apply(ctx, &AffineMap { dims: 0, syms: 0, results: alloc::vec![AffineExpr::Const(0)] }, &[]);
                out.push(self.b.value(ctx, z));
            }
        }
        Some(out)
    }
}
