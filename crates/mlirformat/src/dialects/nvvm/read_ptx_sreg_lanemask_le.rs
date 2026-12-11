use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.lanemask.le",
    format = "attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct LaneMaskLeOp {
    pub res: Type<'static>,
}
