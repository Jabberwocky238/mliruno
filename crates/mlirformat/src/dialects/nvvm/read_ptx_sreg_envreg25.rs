use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.envreg25",
    format = "attr-dict `:` type($res)",
    traits(I32(res), Pure)
)]
pub struct EnvReg25Op {
    pub res: Ty,
}
