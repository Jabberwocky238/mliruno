use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.envreg3",
    format = "attr-dict `:` type($res)",
    traits(I32(res), Pure)
)]
pub struct EnvReg3Op {
    pub res: Ty,
}
