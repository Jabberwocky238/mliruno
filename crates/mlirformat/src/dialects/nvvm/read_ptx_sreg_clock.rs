use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.clock",
    format = "attr-dict `:` type($res)",
    traits(I32(res))
)]
pub struct ClockOp {
    pub res: Type<'static>,
}
