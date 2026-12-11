use super::*;

#[mlir::op(
    "rocdl.cluster.workgroup.id.y",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct ClusterWorkgroupIdYOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
