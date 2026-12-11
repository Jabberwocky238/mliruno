use super::*;

#[mlir::op(
    "rocdl.cluster.id.y",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct ClusterIdYOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
