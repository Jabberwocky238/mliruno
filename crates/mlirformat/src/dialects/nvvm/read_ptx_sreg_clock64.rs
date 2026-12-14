use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.clock64",
    format = "attr-dict `:` type($res)",
    traits(I64(res))
)]
pub struct Clock64Op {
    pub res: Type<'static>,
}
