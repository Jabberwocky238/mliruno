use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.ntid.y",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct BlockDimYOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
