use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.lanemask.eq",
    format = "attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct LaneMaskEqOp {
    pub res: Type<'static>,
}
