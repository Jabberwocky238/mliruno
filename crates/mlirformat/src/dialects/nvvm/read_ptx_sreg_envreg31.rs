use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.envreg31",
    format = "attr-dict `:` type($res)",
    traits(I32(res), Pure)
)]
pub struct EnvReg31Op {
    pub res: Ty,
}
