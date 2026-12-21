use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.envreg13",
    format = "attr-dict `:` type($res)",
    traits(I32(res), Pure)
)]
pub struct EnvReg13Op {
    pub res: Ty,
}
