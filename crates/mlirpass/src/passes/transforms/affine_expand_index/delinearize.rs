//! `affine.delinearize_index` → `floordivsi` / 非负余数 / `divsi`（上游 `lowerAffineDelinearizeIndexOp`）。

use mlirformat::Const;
use alloc::vec::Vec;

use mlircontext::OpId;
use mlirformat::dialects::affine;

use super::IndexBuilder;
use crate::{RuleRewriter, Rule};

pub(super) struct LowerDelinearize;

impl<'a> Rule<'a> for LowerDelinearize {
    type Root = affine::DelinearizeIndexOp;

    fn rewrite(&self, x: &affine::DelinearizeIndexOp, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let linear = x.linear_index;
        let n = x.multi_index.len();
        if n == 1 {
            rw.replace(op, &[linear]);
            return true;
        }
        let statics = Const::ints_of(ctx, x.static_basis).unwrap_or_default();
        let statics = if n == statics.len() { &statics[1..] } else { &statics[..] };
        let ty = rw.ssa().value(linear).ty();
        let mut b = IndexBuilder::new(rw, op, ty);
        let mut strides = b.strides(ctx, &x.dynamic_basis, statics, true);
        for s in &mut strides {
            *s = b.broadcast(ctx, *s);
        }
        let zero = b.zero(ctx);
        let mut results = Vec::with_capacity(n);
        results.push(b.floordiv(linear, strides[0]));
        for w in strides.windows(2) {
            let m = b.modulo(ctx, linear, w[0], zero);
            results.push(b.div(m, w[1]));
        }
        let last = *strides.last().expect("至少一个步长");
        results.push(b.modulo(ctx, linear, last, zero));
        b.rw().replace(op, &results);
        true
    }
}
