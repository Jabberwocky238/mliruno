use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.ntid.x",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct BlockDimXOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
