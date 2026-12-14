use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.total.smem.size",
    format = "attr-dict `:` type($res)",
    traits(I32(res), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct TotalSmemSizeOp {
    pub res: Type<'static>,
}
