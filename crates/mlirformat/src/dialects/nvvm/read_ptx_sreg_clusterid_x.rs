use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.clusterid.x",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct ClusterIdXOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
