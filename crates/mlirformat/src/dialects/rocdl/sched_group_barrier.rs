use super::*;

use mlircontext::Attr;

#[mlir::op(
    "rocdl.sched.group.barrier",
    format = "$mask `,` $size `,` $groupId attr-dict",
    traits(AnyAttrOf<(RocdlSchedGroupMaskAttr,)>(mask), I32Attr(size), I32Attr(group_id))
)]
pub struct SchedGroupBarrierOp {
    #[attr(dialect = "rocdl<sched_group_mask")]
    pub mask: Attr,
    #[attr(int = "i32")]
    pub size: Attr,
    #[name = "groupId"]
    #[attr(int = "i32")]
    pub group_id: Attr,
}
