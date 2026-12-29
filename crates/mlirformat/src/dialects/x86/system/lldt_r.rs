use super::*;

/// `lldt`（寄存器）
#[mlir::op(
    "x86.lldt_r",
    asmfmt = "lldt $src1:r16",
    mcfmt = "0F 00 /2(src1)"
)]
#[derive(PartialEq)]
pub struct LldtR {
    pub src1: ValueId,
}
