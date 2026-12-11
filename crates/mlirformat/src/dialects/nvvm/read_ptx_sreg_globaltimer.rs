use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.globaltimer",
    format = "attr-dict `:` type($res)"
)]
pub struct GlobalTimerOp {
    pub res: Type<'static>,
}
