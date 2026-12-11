use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.ctaid.x",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct BlockIdXOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
