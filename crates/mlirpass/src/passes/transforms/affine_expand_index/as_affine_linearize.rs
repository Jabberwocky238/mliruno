//! `affine.linearize_index` → 一个 `affine.apply` 的乘加（上游 `AffineExpandIndexOpsAsAffine.cpp` 的 `LowerLinearizeIndexOps`）；
//! 向量逐元素展开。

use alloc::vec::Vec;

use mlircontext::OpId;
use mlirformat::{Shaped, Const};
use mlirformat::dialects::affine;

use super::VectorUnroll;
use crate::passes::affine_apply::{ComposedApply, Ofr};
use crate::{Rewriter, Rule};

pub(super) struct LinearizeAsAffine;

impl<'a> Rule<'a> for LinearizeAsAffine {
    type Root = affine::LinearizeIndexOp;

    fn rewrite(&self, x: &affine::LinearizeIndexOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let statics = Const::ints_of(ctx, x.static_basis).unwrap_or_default();
        let basis = Ofr::mixed(&statics, &x.dynamic_basis);
        let r = rw.ssa().op(op).results()[0];
        let ty = rw.ssa().value(r).ty();
        let Some(vty) = Shaped::vector(ty, ctx) else {
            let mut b = ComposedApply::new(rw, op);
            let v = if x.multi_index.is_empty() {
                b.value(ctx, Ofr::C(0))
            } else {
                let multi: Vec<Ofr> = x.multi_index.iter().map(|&v| b.composer().ofr(v)).collect();
                let l = b.linearize(ctx, &multi, &basis);
                b.value(ctx, l)
            };
            rw.replace(op, &[v]);
            return true;
        };
        if vty.shape.is_some_and(|d| d.iter().any(|x| matches!(x, mlircontext::Dim::Scalable(_)))) {
            return false;
        }
        let mut u = VectorUnroll::new(rw, op, ty.clone());
        let mut result = u.poison();
        for pos in u.positions(ctx) {
            let scalars: Vec<Ofr> = x.multi_index.iter().map(|&v| Ofr::V(u.extract(ctx, v, &pos))).collect();
            let mut b = ComposedApply::new(u.rw(), op);
            let l = b.linearize(ctx, &scalars, &basis);
            let s = b.value(ctx, l);
            result = u.insert(ctx, s, result, &pos);
        }
        rw.replace(op, &[result]);
        true
    }
}
