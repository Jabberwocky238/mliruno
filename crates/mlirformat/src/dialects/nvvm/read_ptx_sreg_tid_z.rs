use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.tid.z",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct ThreadIdZOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
