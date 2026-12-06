use super::*;

#[mlir::op(
    "gpu.lane_id",
    format = "(`upper_bound` $upper_bound^)? attr-dict",
    results(result),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct LaneIdOp {
    #[attr(int = "index")]
    pub upper_bound: Option<Attribute<'static>>,
    #[dtype(is = index)]
    pub result: Type<'static>,
}
