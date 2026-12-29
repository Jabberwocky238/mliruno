use crate::dialects::rocdl::SchedGroupMask;
use super::*;

/// Barrier that limits the backend scheduler of instruction movement
#[mlir::op(
    "amdgpu.sched_barrier",
    format = "`allow` `=` $opts attr-dict"
)]
pub struct SchedBarrierOp {
    pub opts: SchedGroupMask,
}
