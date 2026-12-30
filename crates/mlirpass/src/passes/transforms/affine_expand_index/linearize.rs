//! `affine.linearize_index` → `Σ idx[i] * stride[i]`（上游 `lowerAffineLinearizeIndexOp`）：
//! 加法按各项在外层循环里不变的层数从多到少排（稳定排序），便于之后外提。

use mlirformat::Const;
use alloc::vec::Vec;

use mlircontext::{OpId, ValueId};
use mlirformat::dialects::affine;
use mlircontext::StaticSingleAssignment;

use super::{IndexBuilder, LoopInvariantCodeMotion};
use crate::{RuleRewriter, Rule};

pub(super) struct LowerLinearize;

impl<'a> Rule<'a> for LowerLinearize {
    type Root = affine::LinearizeIndexOp;

    fn rewrite(&self, x: &affine::LinearizeIndexOp, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let ty = rw.ssa().op(op).results()[0];
        let ty = rw.ssa().value(ty).ty();
        let mut b = IndexBuilder::new(rw, op, ty);
        if x.multi_index.is_empty() {
            let z = b.zero(ctx);
            b.rw().replace(op, &[z]);
            return true;
        }
        let n = x.multi_index.len();
        let statics = Const::ints_of(ctx, x.static_basis).unwrap_or_default();
        let statics = if n == statics.len() { &statics[1..] } else { &statics[..] };
        let mut strides = b.strides(ctx, &x.dynamic_basis, statics, x.disjoint);
        for s in &mut strides {
            *s = b.broadcast(ctx, *s);
        }
        let mut scaled: Vec<(ValueId, usize)> = Vec::with_capacity(n);
        for (&stride, &idx) in strides.iter().zip(&x.multi_index) {
            let v = b.mul(idx, stride, "nsw");
            scaled.push((v, invariant_loops(b.rw().ssa(), op, idx)));
        }
        let last = x.multi_index[n - 1];
        scaled.push((last, invariant_loops(b.rw().ssa(), op, last)));
        scaled.sort_by(|l, r| r.1.cmp(&l.1));
        let mut acc = scaled[0].0;
        for &(v, _) in &scaled[1..] {
            acc = b.add(acc, v);
        }
        b.rw().replace(op, &[acc]);
        true
    }
}

/// 上游 `numEnclosingInvariantLoops`：从 `user` 往外，`v` 定义在循环外的连续循环层数
fn invariant_loops(ssa: &StaticSingleAssignment<'_>, user: OpId, v: ValueId) -> usize {
    // `v` 所在位置的祖先 op
    let owner = ssa.value(v).block().and_then(|b| ssa.block(b).parent_op());
    let inside = |l: OpId| owner.is_some_and(|o| o == l || ssa.op(o).ancestors().any(|a| a == l));
    ssa.op(user).ancestors().filter(|&l| !LoopInvariantCodeMotion::upstream_loop_regions(ssa, l).is_empty()).take_while(|&l| !inside(l)).count()
}
