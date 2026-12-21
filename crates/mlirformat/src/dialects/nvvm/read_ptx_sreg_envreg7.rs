use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.envreg7",
    format = "attr-dict `:` type($res)",
    traits(I32(res), Pure)
)]
pub struct EnvReg7Op {
    pub res: Ty,
}
