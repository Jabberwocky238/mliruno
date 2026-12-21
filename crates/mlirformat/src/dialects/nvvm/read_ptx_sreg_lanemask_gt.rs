use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.lanemask.gt",
    format = "attr-dict `:` type($res)",
    traits(I32(res), Pure)
)]
pub struct LaneMaskGtOp {
    pub res: Ty,
}
