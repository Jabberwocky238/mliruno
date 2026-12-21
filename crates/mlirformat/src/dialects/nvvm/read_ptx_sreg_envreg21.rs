use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.envreg21",
    format = "attr-dict `:` type($res)",
    traits(I32(res), Pure)
)]
pub struct EnvReg21Op {
    pub res: Ty,
}
