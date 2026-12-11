use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.lanemask.gt",
    format = "attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct LaneMaskGtOp {
    pub res: Type<'static>,
}
