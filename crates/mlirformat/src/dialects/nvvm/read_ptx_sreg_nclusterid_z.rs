use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.nclusterid.z",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct ClusterDimZOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
