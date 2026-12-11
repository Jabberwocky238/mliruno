use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.cluster.nctaid.z",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct ClusterDimBlocksZOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
