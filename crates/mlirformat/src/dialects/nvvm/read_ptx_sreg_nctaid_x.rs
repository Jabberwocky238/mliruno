use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.nctaid.x",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct GridDimXOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
