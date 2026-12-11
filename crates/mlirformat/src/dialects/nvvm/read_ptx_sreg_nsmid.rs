use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.nsmid",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct SmDimOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
