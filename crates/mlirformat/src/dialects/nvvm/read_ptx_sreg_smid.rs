use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.smid",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct SmIdOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
