use super::*;

#[mlir::op(
    "rocdl.sched.group.barrier",
    format = "$mask `,` $size `,` $groupId attr-dict",
    traits(SchedGroupBarrier(mask, size, group_id))
)]
pub struct SchedGroupBarrierOp {
    #[attr(dialect = "rocdl<sched_group_mask")]
    pub mask: Attribute<'static>,
    #[attr(int = "i32")]
    pub size: Attribute<'static>,
    #[name = "groupId"]
    #[attr(int = "i32")]
    pub group_id: Attribute<'static>,
}
