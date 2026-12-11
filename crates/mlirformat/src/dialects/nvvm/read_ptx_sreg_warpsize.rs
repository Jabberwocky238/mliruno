use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.warpsize",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct WarpSizeOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
