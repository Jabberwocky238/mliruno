use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.nclusterid.y",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct ClusterDimYOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
