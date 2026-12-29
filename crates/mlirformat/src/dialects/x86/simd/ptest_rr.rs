use super::*;

/// `ptest`（寄存器、寄存器）
#[mlir::op(
    "x86.ptest_rr",
    asmfmt = "ptest $src1:xmm1, $src2:xmm2",
    mcfmt = "66 0F 38 17 /r(src1, src2)"
)]
#[derive(PartialEq)]
pub struct PtestRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub eflags: Eflags,
}
