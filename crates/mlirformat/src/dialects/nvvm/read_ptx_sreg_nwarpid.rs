use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.nwarpid",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct WarpDimOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
