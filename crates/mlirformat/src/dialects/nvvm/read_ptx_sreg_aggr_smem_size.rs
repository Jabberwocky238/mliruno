use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.aggr.smem.size",
    format = "attr-dict `:` type($res)",
    traits(I32(res), Pure)
)]
pub struct AggrSmemSizeOp {
    pub res: Ty,
}
