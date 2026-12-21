use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.envreg29",
    format = "attr-dict `:` type($res)",
    traits(I32(res), Pure)
)]
pub struct EnvReg29Op {
    pub res: Ty,
}
