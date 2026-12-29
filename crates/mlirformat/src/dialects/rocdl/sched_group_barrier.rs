use super::*;

use mlircontext::Attr;

#[mlir::op(
    "rocdl.sched.group.barrier",
    format = "$mask `,` $size `,` $groupId attr-dict",
    traits(I32Attr(size), I32Attr(group_id))
)]
pub struct SchedGroupBarrierOp {
    pub mask: SchedGroupMask,
    #[attr(int = "i32")]
    pub size: Attr,
    #[name = "groupId"]
    #[attr(int = "i32")]
    pub group_id: Attr,
}
