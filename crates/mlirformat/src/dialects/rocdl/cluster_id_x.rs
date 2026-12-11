use super::*;

#[mlir::op(
    "rocdl.cluster.id.x",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct ClusterIdXOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
