use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.lanemask.ge",
    format = "attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct LaneMaskGeOp {
    pub res: Type<'static>,
}
