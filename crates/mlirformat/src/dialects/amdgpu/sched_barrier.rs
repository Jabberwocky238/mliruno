use super::*;

use mlircontext::Attr;

/// Barrier that limits the backend scheduler of instruction movement
#[mlir::op(
    "amdgpu.sched_barrier",
    format = "`allow` `=` $opts attr-dict",
    traits(AnyAttrOf<(ROCDL_SchedGroupMaskAttr,)>(opts))
)]
pub struct SchedBarrierOp {
    #[attr(dialect = "rocdl<sched_group_mask")]
    pub opts: Attr,
}
