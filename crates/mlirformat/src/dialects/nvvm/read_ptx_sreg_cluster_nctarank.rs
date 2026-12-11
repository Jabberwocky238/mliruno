use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.cluster.nctarank",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct ClusterDimOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
