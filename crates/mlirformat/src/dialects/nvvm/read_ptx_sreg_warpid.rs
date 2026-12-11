use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.warpid",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct WarpIdOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
