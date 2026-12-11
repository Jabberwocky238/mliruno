use super::*;

#[mlir::op(
    "rocdl.cluster.workgroup.id.x",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct ClusterWorkgroupIdXOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
