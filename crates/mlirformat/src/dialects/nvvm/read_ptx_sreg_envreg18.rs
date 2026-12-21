use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.envreg18",
    format = "attr-dict `:` type($res)",
    traits(I32(res), Pure)
)]
pub struct EnvReg18Op {
    pub res: Ty,
}
