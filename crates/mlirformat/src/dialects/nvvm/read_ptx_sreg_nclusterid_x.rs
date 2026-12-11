use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.nclusterid.x",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct ClusterDimXOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
