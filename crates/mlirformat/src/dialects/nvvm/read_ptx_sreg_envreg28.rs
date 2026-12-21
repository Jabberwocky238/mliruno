use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.envreg28",
    format = "attr-dict `:` type($res)",
    traits(I32(res), Pure)
)]
pub struct EnvReg28Op {
    pub res: Ty,
}
