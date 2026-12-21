use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.envreg26",
    format = "attr-dict `:` type($res)",
    traits(I32(res), Pure)
)]
pub struct EnvReg26Op {
    pub res: Ty,
}
