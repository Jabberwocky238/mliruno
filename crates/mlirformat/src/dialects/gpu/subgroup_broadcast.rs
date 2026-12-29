use super::*;

#[mlir::op(
    "gpu.subgroup_broadcast",
    format = "$src `,` $broadcast_type ($lane^)? attr-dict `:` type($result)",
    traits(Elementwise, NoMemoryEffect, Scalarizable, Tensorizable, Vectorizable, AllTypesMatch(src, result))
)]
pub struct SubgroupBroadcastOp {
    pub src: ValueId,
    #[dtype(is = i32)]
    pub lane: Vec<ValueId>,
    pub broadcast_type: BroadcastType,
    pub result: Ty,
}
