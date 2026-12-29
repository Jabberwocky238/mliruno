use super::*;

/// `vmaskmovdqu`（寄存器、寄存器）
#[mlir::op(
    "x86.vmaskmovdqu_rr",
    asmfmt = "vmaskmovdqu $src1:xmm1, $src2:xmm2",
    mcfmt = "VEX.128.66.0F.WIG F7 /r(src1, src2)"
)]
#[derive(PartialEq)]
pub struct VmaskmovdquRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub rdi: ValueId,
}
