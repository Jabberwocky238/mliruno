use super::*;

use mlircontext::Attr;

#[mlir::op(
    "rocdl.sched.barrier",
    format = "$mask attr-dict",
    traits(AnyAttrOf<(RocdlSchedGroupMaskAttr,)>(mask))
)]
pub struct SchedBarrierOp {
    #[attr(dialect = "rocdl<sched_group_mask")]
    pub mask: Attr,
}
