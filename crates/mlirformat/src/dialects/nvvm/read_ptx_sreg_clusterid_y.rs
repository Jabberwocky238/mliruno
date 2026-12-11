use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.clusterid.y",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct ClusterIdYOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
