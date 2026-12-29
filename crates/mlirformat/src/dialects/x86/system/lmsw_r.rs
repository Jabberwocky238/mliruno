use super::*;

/// `lmsw`（寄存器）
#[mlir::op(
    "x86.lmsw_r",
    asmfmt = "lmsw $src1:r16",
    mcfmt = "0F 01 /6(src1)"
)]
#[derive(PartialEq)]
pub struct LmswR {
    pub src1: ValueId,
}
