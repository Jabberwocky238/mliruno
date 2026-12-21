use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.dynamic.smem.size",
    format = "attr-dict `:` type($res)",
    traits(I32(res), Pure)
)]
pub struct DynamicSmemSizeOp {
    pub res: Ty,
}
