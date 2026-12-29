use super::*;

/// `maskmovdqu`（寄存器、寄存器）
#[mlir::op(
    "x86.maskmovdqu_rr",
    asmfmt = "maskmovdqu $src1:xmm1, $src2:xmm2",
    mcfmt = "66 0F F7 /r(src1, src2)"
)]
#[derive(PartialEq)]
pub struct MaskmovdquRr64 {
    pub src1: ValueId,
    pub src2: ValueId,
    pub rdi: ValueId,
}
