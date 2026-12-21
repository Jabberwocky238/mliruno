use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.envreg20",
    format = "attr-dict `:` type($res)",
    traits(I32(res), Pure)
)]
pub struct EnvReg20Op {
    pub res: Ty,
}
