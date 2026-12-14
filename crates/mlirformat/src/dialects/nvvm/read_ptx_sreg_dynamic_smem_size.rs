use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.dynamic.smem.size",
    format = "attr-dict `:` type($res)",
    traits(I32(res), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct DynamicSmemSizeOp {
    pub res: Type<'static>,
}
