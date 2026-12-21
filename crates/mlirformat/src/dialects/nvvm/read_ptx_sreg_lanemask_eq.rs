use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.lanemask.eq",
    format = "attr-dict `:` type($res)",
    traits(I32(res), Pure)
)]
pub struct LaneMaskEqOp {
    pub res: Ty,
}
