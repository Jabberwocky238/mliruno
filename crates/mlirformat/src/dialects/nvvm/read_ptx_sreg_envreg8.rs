use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.envreg8",
    format = "attr-dict `:` type($res)",
    traits(I32(res), Pure)
)]
pub struct EnvReg8Op {
    pub res: Ty,
}
