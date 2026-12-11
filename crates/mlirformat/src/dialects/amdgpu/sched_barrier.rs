use super::*;

/// Barrier that limits the backend scheduler of instruction movement
#[mlir::op(
    "amdgpu.sched_barrier",
    format = "`allow` `=` $opts attr-dict"
)]
pub struct SchedBarrierOp {
    #[attr(dialect = "rocdl<sched_group_mask")]
    pub opts: Attribute<'static>,
}
