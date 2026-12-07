//! `affine.delinearize_index` → `floordivsi` / 非负余数 / `divsi`（上游 `lowerAffineDelinearizeIndexOp`）。

use alloc::vec::Vec;

use mlircontext::OpId;
use mlirformat::dialects::affine;

use super::IndexBuilder;
use crate::{Rewriter, Rule};

pub(super) struct LowerDelinearize;

impl<'a> Rule<'a> for LowerDelinearize {
    type Root = affine::DelinearizeIndexOp;

    fn rewrite(&self, x: &affine::DelinearizeIndexOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let linear = x.linear_index;
        let n = x.multi_index.len();
        if n == 1 {
            rw.replace(op, &[linear]);
            return true;
        }
        let statics = x.static_basis.dense_values().unwrap_or_default();
        let statics = if n == statics.len() { &statics[1..] } else { &statics[..] };
        let ty = rw.ssa().value(linear).ty().owned();
        let mut b = IndexBuilder::new(rw, op, ty);
        let mut strides = b.strides(&x.dynamic_basis, statics, true);
        for s in &mut strides {
            *s = b.broadcast(*s);
        }
        let zero = b.zero();
        let mut results = Vec::with_capacity(n);
        results.push(b.floordiv(linear, strides[0]));
        for w in strides.windows(2) {
            let m = b.modulo(linear, w[0], zero);
            results.push(b.div(m, w[1]));
        }
        let last = *strides.last().expect("至少一个步长");
        results.push(b.modulo(linear, last, zero));
        b.rw().replace(op, &results);
        true
    }
}
