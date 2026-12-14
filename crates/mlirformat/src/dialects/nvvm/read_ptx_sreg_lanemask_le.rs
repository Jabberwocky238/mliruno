use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.lanemask.le",
    format = "attr-dict `:` type($res)",
    traits(I32(res), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct LaneMaskLeOp {
    pub res: Type<'static>,
}
