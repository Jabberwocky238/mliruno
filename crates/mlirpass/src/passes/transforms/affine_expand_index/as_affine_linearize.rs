//! `affine.linearize_index` → 一个 `affine.apply` 的乘加（上游 `AffineExpandIndexOpsAsAffine.cpp` 的 `LowerLinearizeIndexOps`）；
//! 向量逐元素展开。

use alloc::vec::Vec;

use mlircontext::{OpId, VectorType};
use mlirformat::dialects::affine;

use super::VectorUnroll;
use crate::passes::affine_apply::{ComposedApply, MapComposer, Ofr};
use crate::{Rewriter, Rule};

pub(super) struct LinearizeAsAffine;

impl<'a> Rule<'a> for LinearizeAsAffine {
    type Root = affine::LinearizeIndexOp;

    fn rewrite(&self, x: &affine::LinearizeIndexOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let statics = x.static_basis.dense_values().unwrap_or_default();
        let basis = MapComposer::mixed(&statics, &x.dynamic_basis);
        let r = rw.ssa().op(op).result(0);
        let ty = rw.ssa().value(r).ty().owned();
        let Ok(vty) = VectorType::try_from(&ty) else {
            let mut b = ComposedApply::new(rw, op);
            let v = if x.multi_index.is_empty() {
                b.value(Ofr::C(0))
            } else {
                let multi: Vec<Ofr> = x.multi_index.iter().map(|&v| b.composer().ofr(v)).collect();
                let l = b.linearize(&multi, &basis);
                b.value(l)
            };
            rw.replace(op, &[v]);
            return true;
        };
        if vty.is_scalable() {
            return false;
        }
        let mut u = VectorUnroll::new(rw, op, ty.clone());
        let mut result = u.poison();
        for pos in u.positions() {
            let scalars: Vec<Ofr> = x.multi_index.iter().map(|&v| Ofr::V(u.extract(v, &pos))).collect();
            let mut b = ComposedApply::new(u.rw(), op);
            let l = b.linearize(&scalars, &basis);
            let s = b.value(l);
            result = u.insert(s, result, &pos);
        }
        rw.replace(op, &[result]);
        true
    }
}
