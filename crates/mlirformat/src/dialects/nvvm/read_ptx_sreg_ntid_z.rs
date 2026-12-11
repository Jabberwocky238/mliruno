use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.ntid.z",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct BlockDimZOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
