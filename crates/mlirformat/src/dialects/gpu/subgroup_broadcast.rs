use super::*;

#[mlir::op(
    "gpu.subgroup_broadcast",
    format = "$src `,` $broadcast_type ($lane^)? attr-dict `:` type($result)",
    results(result),
    traits(ConditionallySpeculatable, Elementwise, NoMemoryEffect, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct SubgroupBroadcastOp {
    #[slot(result)]
    pub src: ValueId,
    #[slot(lane_ty)]
    pub lane: Vec<ValueId>,
    #[attr(dialect = "gpu<broadcast")]
    pub broadcast_type: Attribute<'static>,
    #[dtype(is = i32)]
    pub lane_ty: Type<'static>,
    pub result: Type<'static>,
}
