use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.tid.y",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct ThreadIdYOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
