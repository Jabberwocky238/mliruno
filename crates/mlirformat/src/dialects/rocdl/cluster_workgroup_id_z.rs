use super::*;

#[mlir::op(
    "rocdl.cluster.workgroup.id.z",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct ClusterWorkgroupIdZOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
