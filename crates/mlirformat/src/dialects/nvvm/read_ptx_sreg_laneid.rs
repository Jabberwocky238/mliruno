use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.laneid",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct LaneIdOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
