use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.lanemask.eq",
    format = "attr-dict `:` type($res)",
    traits(I32(res), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct LaneMaskEqOp {
    pub res: Type<'static>,
}
