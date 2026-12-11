use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.gridid",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct GridIdOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
