use super::*;

/// `ktestb`（寄存器、寄存器）
#[mlir::op(
    "x86.ktestb_rr",
    asmfmt = "ktestb $src1:k1, $src2:k2",
    mcfmt = "VEX.128.66.0F.W0 99 /r(src1, src2)"
)]
#[derive(PartialEq)]
pub struct KtestbRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub eflags: Eflags,
}
