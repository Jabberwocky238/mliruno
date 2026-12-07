//! `affine.delinearize_index` → `affine.apply` 的除余（上游 `AffineExpandIndexOpsAsAffine.cpp` 的 `LowerDelinearizeIndexOps`）；
//! 向量逐元素展开。

use alloc::vec::Vec;

use mlircontext::{OpId, ValueId, VectorType};
use mlirformat::dialects::affine;

use super::VectorUnroll;
use crate::passes::affine_apply::{ComposedApply, MapComposer, Ofr};
use crate::{Rewriter, Rule};

pub(super) struct DelinearizeAsAffine;

impl DelinearizeAsAffine {
    /// 上游 `getEffectiveBasis`：有最外界时去掉它
    fn effective_basis(x: &affine::DelinearizeIndexOp) -> Vec<Ofr> {
        let statics = x.static_basis.dense_values().unwrap_or_default();
        if x.multi_index.len() == statics.len() {
            let dynamic = if statics[0] == i64::MIN { &x.dynamic_basis[1..] } else { &x.dynamic_basis[..] };
            return MapComposer::mixed(&statics[1..], dynamic);
        }
        MapComposer::mixed(&statics, &x.dynamic_basis)
    }
}

impl<'a> Rule<'a> for DelinearizeAsAffine {
    type Root = affine::DelinearizeIndexOp;

    fn rewrite(&self, x: &affine::DelinearizeIndexOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let basis = Self::effective_basis(x);
        let ty = rw.ssa().value(x.linear_index).ty().owned();
        let Ok(vty) = VectorType::try_from(&ty) else {
            let results = ComposedApply::new(rw, op).delinearize(x.linear_index, &basis, false);
            rw.replace(op, &results);
            return true;
        };
        if vty.is_scalable() {
            return false;
        }
        let mut u = VectorUnroll::new(rw, op, ty.clone());
        let poison = u.poison();
        let mut vecs: Vec<ValueId> = alloc::vec![poison; x.multi_index.len()];
        for pos in u.positions() {
            let scalar = u.extract(x.linear_index, &pos);
            let scalars = ComposedApply::new(u.rw(), op).delinearize(scalar, &basis, false);
            for (r, s) in vecs.iter_mut().zip(scalars) {
                *r = u.insert(s, *r, &pos);
            }
        }
        rw.replace(op, &vecs);
        true
    }
}
