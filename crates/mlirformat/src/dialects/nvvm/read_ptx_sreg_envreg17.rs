use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.envreg17",
    format = "attr-dict `:` type($res)",
    traits(I32(res), Pure)
)]
pub struct EnvReg17Op {
    pub res: Ty,
}
