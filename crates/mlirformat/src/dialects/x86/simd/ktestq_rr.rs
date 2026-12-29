use super::*;

/// `ktestq`（寄存器、寄存器）
#[mlir::op(
    "x86.ktestq_rr",
    asmfmt = "ktestq $src1:k1, $src2:k2",
    mcfmt = "VEX.128.0F.W1 99 /r(src1, src2)"
)]
#[derive(PartialEq)]
pub struct KtestqRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub eflags: Eflags,
}
