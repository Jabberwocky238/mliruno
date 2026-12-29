use super::*;

use mlircontext::Attr;

#[mlir::op(
    "rocdl.sched.barrier",
    format = "$mask attr-dict",
    traits(AnyAttrOf<(ROCDL_SchedGroupMaskAttr,)>(mask))
)]
pub struct SchedBarrierOp {
    #[attr(dialect = "rocdl<sched_group_mask")]
    pub mask: Attr,
}
