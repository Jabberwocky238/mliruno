use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.aggr.smem.size",
    format = "attr-dict `:` type($res)",
    traits(I32(res), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct AggrSmemSizeOp {
    pub res: Type<'static>,
}
