use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.envreg12",
    format = "attr-dict `:` type($res)",
    traits(I32(res), Pure)
)]
pub struct EnvReg12Op {
    pub res: Ty,
}
