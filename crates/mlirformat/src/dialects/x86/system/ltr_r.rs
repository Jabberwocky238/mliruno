use super::*;

/// `ltr`（寄存器）
#[mlir::op(
    "x86.ltr_r",
    asmfmt = "ltr $src1:r16",
    mcfmt = "0F 00 /3(src1)"
)]
#[derive(PartialEq)]
pub struct LtrR {
    pub src1: ValueId,
}
