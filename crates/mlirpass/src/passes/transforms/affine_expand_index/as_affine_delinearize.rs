//! `affine.delinearize_index` → `affine.apply` 的除余（上游 `AffineExpandIndexOpsAsAffine.cpp` 的 `LowerDelinearizeIndexOps`）；
//! 向量逐元素展开。

use alloc::vec::Vec;

use mlircontext::{OpId, ValueId, Context};
use mlirformat::{Shaped, Const};
use mlirformat::dialects::affine;

use super::VectorUnroll;
use crate::passes::affine_apply::{ComposedApply, Ofr};
use crate::{Rewriter, Rule};

pub(super) struct DelinearizeAsAffine;

impl DelinearizeAsAffine {
    /// 上游 `getEffectiveBasis`：有最外界时去掉它
    fn effective_basis(ctx: &Context, x: &affine::DelinearizeIndexOp) -> Vec<Ofr> {
        let statics = Const::ints_of(ctx, x.static_basis).unwrap_or_default();
        if x.multi_index.len() == statics.len() {
            let dynamic = if statics[0] == i64::MIN { &x.dynamic_basis[1..] } else { &x.dynamic_basis[..] };
            return Ofr::mixed(&statics[1..], dynamic);
        }
        Ofr::mixed(&statics, &x.dynamic_basis)
    }
}

impl<'a> Rule<'a> for DelinearizeAsAffine {
    type Root = affine::DelinearizeIndexOp;

    fn rewrite(&self, x: &affine::DelinearizeIndexOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let basis = Self::effective_basis(ctx, x);
        let ty = rw.ssa().value(x.linear_index).ty();
        let Some(vty) = Shaped::vector(ty, ctx) else {
            let results = ComposedApply::new(rw, op).delinearize(ctx, x.linear_index, &basis, false);
            rw.replace(op, &results);
            return true;
        };
        if vty.shape.is_some_and(|d| d.iter().any(|x| matches!(x, mlircontext::Dim::Scalable(_)))) {
            return false;
        }
        let mut u = VectorUnroll::new(rw, op, ty.clone());
        let poison = u.poison();
        let mut vecs: Vec<ValueId> = alloc::vec![poison; x.multi_index.len()];
        for pos in u.positions(ctx) {
            let scalar = u.extract(ctx, x.linear_index, &pos);
            let scalars = ComposedApply::new(u.rw(), op).delinearize(ctx, scalar, &basis, false);
            for (r, s) in vecs.iter_mut().zip(scalars) {
                *r = u.insert(ctx, s, *r, &pos);
            }
        }
        rw.replace(op, &vecs);
        true
    }
}
