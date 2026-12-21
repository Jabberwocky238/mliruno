use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.envreg4",
    format = "attr-dict `:` type($res)",
    traits(I32(res), Pure)
)]
pub struct EnvReg4Op {
    pub res: Ty,
}
