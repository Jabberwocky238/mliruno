use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.globaltimer.lo",
    format = "attr-dict `:` type($res)",
    traits(I32(res))
)]
pub struct GlobalTimerLoOp {
    pub res: Type<'static>,
}
