use super::*;

#[mlir::op(
    "gpu.subgroup_size",
    format = "(`upper_bound` $upper_bound^)? attr-dict `:` type($result)",
    results(result),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct SubgroupSizeOp {
    #[attr(int = "index")]
    pub upper_bound: Option<Attribute<'static>>,
    #[dtype(is = index)]
    pub result: Type<'static>,
}
