use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.ctaid.y",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct BlockIdYOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
