use super::*;

/// `maskmovq`（寄存器、寄存器）
#[mlir::op(
    "x86.maskmovq_rr",
    asmfmt = "maskmovq $src1:mm1, $src2:mm2",
    mcfmt = "0F F7 /r(src1, src2)"
)]
#[derive(PartialEq)]
pub struct MaskmovqRr64 {
    pub src1: ValueId,
    pub src2: ValueId,
    pub rdi: ValueId,
}
