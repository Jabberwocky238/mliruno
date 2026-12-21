use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.lanemask.lt",
    format = "attr-dict `:` type($res)",
    traits(I32(res), Pure)
)]
pub struct LaneMaskLtOp {
    pub res: Ty,
}
