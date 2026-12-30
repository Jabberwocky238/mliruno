//! `subview(subview(x))` 合成一个 `subview(x)`（上游 `SubViewOfSubViewFolder`、`mergeOffsetsSizesAndStrides`）。

use alloc::vec::Vec;

use mlircontext::OpId;
use mlirformat::{AffineExpr, AffineMap};
use mlirformat::dialects::memref;

use crate::passes::affine_apply::{ComposedApply, Ofr};
use crate::passes::memref_view::SubViewParts;
use crate::{RuleRewriter, Rule};

pub(super) struct SubViewOfSubView;

impl<'a> Rule<'a> for SubViewOfSubView {
    type Root = memref::SubViewOp;

    fn rewrite(&self, x: &memref::SubViewOp, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(d) = rw.ssa().value(x.source).defining_op() else { return false };
        let Some(src) = rw.ssa().op(d).get::<memref::SubViewOp>() else { return false };
        let (Some(p), Some(c)) = (SubViewParts::of(rw.ssa(), &src), SubViewParts::of(rw.ssa(), x)) else { return false };
        let dropped = p.dropped_dims();
        let n = p.offsets.len();
        let (s0, s1, s2) = (AffineExpr::Sym(0), AffineExpr::Sym(1), AffineExpr::Sym(2));
        let offset_map = AffineMap { dims: 0, syms: 3, results: alloc::vec![s0.clone().mul(s1.clone()).add(s2)] };
        let stride_map = AffineMap { dims: 0, syms: 2, results: alloc::vec![s0.mul(s1)] };
        let mut b = ComposedApply::new(rw, op);
        let (mut offsets, mut sizes, mut strides) = (Vec::with_capacity(n), Vec::with_capacity(n), Vec::with_capacity(n));
        let mut j = 0;
        for i in 0..n {
            if dropped.contains(&i) {
                offsets.push(p.offsets[i]);
                sizes.push(p.sizes[i]);
                strides.push(p.strides[i]);
                continue;
            }
            let (Some(&co), Some(&cs), Some(&ct)) = (c.offsets.get(j), c.sizes.get(j), c.strides.get(j)) else { return false };
            offsets.push(b.apply(ctx, &offset_map, &[co, p.strides[i], p.offsets[i]]));
            sizes.push(cs);
            strides.push(b.apply(ctx, &stride_map, &[ct, p.strides[i]]));
            j += 1;
        }
        let (offsets, static_offsets) = Ofr::split(ctx, &offsets);
        let (sizes, static_sizes) = Ofr::split(ctx, &sizes);
        let (strides, static_strides) = Ofr::split(ctx, &strides);
        let new = memref::SubViewOp { source: src.source, offsets, sizes, strides, static_offsets, static_sizes, static_strides, result: x.result, ..Default::default() };
        b.rw().replace_with(op, &new)
    }
}
