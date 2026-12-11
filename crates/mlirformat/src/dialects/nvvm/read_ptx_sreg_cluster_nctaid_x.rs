use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.cluster.nctaid.x",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct ClusterDimBlocksXOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
