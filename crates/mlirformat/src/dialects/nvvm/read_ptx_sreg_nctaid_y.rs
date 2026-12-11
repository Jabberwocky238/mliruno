use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.nctaid.y",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct GridDimYOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
