use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.envreg27",
    format = "attr-dict `:` type($res)",
    traits(I32(res), Pure)
)]
pub struct EnvReg27Op {
    pub res: Ty,
}
