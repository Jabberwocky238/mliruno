use super::*;

#[mlir::op(
    "gpu.subgroup_broadcast",
    format = "$src `,` $broadcast_type ($lane^)? attr-dict `:` type($result)",
    traits(ConditionallySpeculatable, Elementwise, NoMemoryEffect, Scalarizable, Tensorizable, Vectorizable, AllTypesMatch(src, result))
)]
pub struct SubgroupBroadcastOp {
    pub src: ValueId,
    #[dtype(is = i32)]
    pub lane: Vec<ValueId>,
    #[attr(dialect = "gpu<broadcast")]
    pub broadcast_type: Attribute<'static>,
    pub result: Type<'static>,
}
