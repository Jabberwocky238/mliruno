use super::*;

#[mlir::op(
    "rocdl.cluster.id.z",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct ClusterIdZOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
