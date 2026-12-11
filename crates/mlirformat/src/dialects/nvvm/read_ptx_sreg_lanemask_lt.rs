use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.lanemask.lt",
    format = "attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct LaneMaskLtOp {
    pub res: Type<'static>,
}
