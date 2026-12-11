use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.tid.x",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct ThreadIdXOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
