use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.envreg6",
    format = "attr-dict `:` type($res)",
    traits(I32(res), Pure)
)]
pub struct EnvReg6Op {
    pub res: Ty,
}
