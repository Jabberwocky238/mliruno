use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.ctaid.z",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct BlockIdZOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
