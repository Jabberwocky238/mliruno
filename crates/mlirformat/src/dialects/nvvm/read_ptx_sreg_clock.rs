use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.clock",
    format = "attr-dict `:` type($res)"
)]
pub struct ClockOp {
    pub res: Type<'static>,
}
