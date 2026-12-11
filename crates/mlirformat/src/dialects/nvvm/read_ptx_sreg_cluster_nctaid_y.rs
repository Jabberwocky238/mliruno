use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.cluster.nctaid.y",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct ClusterDimBlocksYOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
