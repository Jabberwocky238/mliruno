//! `AffineLoopInvariantCodeMotion`：把 `affine.for` 里不变的 op 提到循环前（MLIR 的 `-affine-loop-invariant-code-motion`，
//! `AffineLoopInvariantCodeMotion.cpp`）。
//!
//! - 循环由内到外处理，内层提出来的 op 还能被外层再提。
//! - 有副作用的 op 只在循环静态地至少执行一次时才提；仿射读写在同一循环里有对同一 memref 的写（读写时还有读）就不提。


use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::OpId;
use mlirformat::dialects::affine;
use mlircontext::{At, StaticSingleAssignment};

use crate::analysis::AffineInvariance;
use crate::passes::affine_apply::{AffineForLoop, MapComposer};
use crate::{Behaviors, Pass, PassCx, PassError};

pub struct AffineLoopInvariantCodeMotion {
    behaviors: Behaviors,
}

impl Default for AffineLoopInvariantCodeMotion {
    fn default() -> Self {
        Self::new()
    }
}

impl AffineLoopInvariantCodeMotion {
    pub fn new() -> Self {
        Self { behaviors: Behaviors::upstream() }
    }

    /// 上游 `runOnAffineForOp`：要外提的 op（按原顺序）
    fn hoistable(&self, cx: PassCx<'_>, ssa: &StaticSingleAssignment<'_>, lp: OpId, f: affine::ForOp) -> Vec<OpId> {
        let ctx = cx.ctx();
        let composer = MapComposer::new(cx.ctx(), cx.dialects(), ssa, &self.behaviors);
        let guaranteed = AffineForLoop::new(composer, f.clone()).static_trip_count(ctx).is_some_and(|n| n > 0);
        let mut inv = AffineInvariance::new(cx.ctx(), cx.dialects(), ssa, lp, f.region);
        let Some(&body) = ssa.region(f.region).blocks().first() else { return Vec::new() };
        let mut out = Vec::new();
        for o in ssa.block(body).ops() {
            if ssa.op(o).results().iter().any(|&v| ssa.value(v).has_uses()) {
                inv.with_users.insert(o);
            }
            if ssa.op(o).is::<affine::YieldOp>() {
                continue;
            }
            if !guaranteed && !self.behaviors.speculation().pure(cx.ctx(), cx.dialects(), ssa, o) {
                continue;
            }
            if inv.op_invariant(o) {
                out.push(o);
            }
        }
        out
    }
}

impl Pass for AffineLoopInvariantCodeMotion {
    fn name(&self) -> &str {
        "affine-loop-invariant-code-motion"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, root: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        // 后序：内层循环先处理
        for lp in ssa.op(root).postorder() {
            let Some(f) = ssa.op(lp).get::<affine::ForOp>() else { continue };
            for o in self.hoistable(cx, ssa, lp, f) {
                ssa.op_mut(o).move_to(At::Before(lp));
            }
        }
        Ok(())
    }
}
