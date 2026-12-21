use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.envreg0",
    format = "attr-dict `:` type($res)",
    traits(I32(res), Pure)
)]
pub struct EnvReg0Op {
    pub res: Ty,
}
